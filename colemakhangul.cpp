#include <fcitx-utils/inputbuffer.h>
#include <fcitx-utils/key.h>
#include <fcitx-utils/keysym.h>
#include <fcitx-utils/textformatflags.h>
#include <fcitx-utils/utf8.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/event.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <fcitx/text.h>
#include <hangul.h>
#include <memory>
#include <string>

namespace {

std::string ucsToUtf8(const ucschar *s) {
    std::string out;
    if (!s) {
        return out;
    }
    while (*s) {
        out += fcitx::utf8::UCS4ToUTF8(static_cast<uint32_t>(*s));
        ++s;
    }
    return out;
}

// Map Colemak-DH keysym to QWERTY 2-bulsik ASCII expected by libhangul("2").
int colemakDhToQwertyAscii(fcitx::KeySym sym) {
    switch (sym) {
    // Top row: q w f p b j l u y ;
    case FcitxKey_q: return 'q';
    case FcitxKey_Q: return 'Q';
    case FcitxKey_w: return 'w';
    case FcitxKey_W: return 'W';
    case FcitxKey_f: return 'e';
    case FcitxKey_F: return 'E';
    case FcitxKey_p: return 'r';
    case FcitxKey_P: return 'R';
    case FcitxKey_b: return 't';
    case FcitxKey_B: return 'T';
    case FcitxKey_j: return 'y';
    case FcitxKey_J: return 'Y';
    case FcitxKey_l: return 'u';
    case FcitxKey_L: return 'U';
    case FcitxKey_u: return 'i';
    case FcitxKey_U: return 'I';
    case FcitxKey_y: return 'o';
    case FcitxKey_Y: return 'O';
    case FcitxKey_semicolon: return 'p';

    // Home row: a r s t g m n e i (o is ';')
    case FcitxKey_a: return 'a';
    case FcitxKey_A: return 'A';
    case FcitxKey_r: return 's';
    case FcitxKey_R: return 'S';
    case FcitxKey_s: return 'd';
    case FcitxKey_S: return 'D';
    case FcitxKey_t: return 'f';
    case FcitxKey_T: return 'F';
    case FcitxKey_g: return 'g';
    case FcitxKey_G: return 'G';
    case FcitxKey_m: return 'h';
    case FcitxKey_M: return 'H';
    case FcitxKey_n: return 'j';
    case FcitxKey_N: return 'J';
    case FcitxKey_e: return 'k';
    case FcitxKey_E: return 'K';
    case FcitxKey_i: return 'l';
    case FcitxKey_I: return 'L';
    case FcitxKey_o: return 'p'; // ㅔ
    case FcitxKey_O: return 'P'; // ㅖ

    // Bottom row: z x c d v k h
    case FcitxKey_z: return 'z';
    case FcitxKey_Z: return 'Z';
    case FcitxKey_x: return 'x';
    case FcitxKey_X: return 'X';
    case FcitxKey_c: return 'c';
    case FcitxKey_C: return 'C';
    case FcitxKey_d: return 'v';
    case FcitxKey_D: return 'V';
    case FcitxKey_v: return 'b';
    case FcitxKey_V: return 'B';
    case FcitxKey_k: return 'n';
    case FcitxKey_K: return 'N';
    case FcitxKey_h: return 'm';
    case FcitxKey_H: return 'M';

    default:
        return 0;
    }
}

class ColemakHangulState : public fcitx::InputContextProperty {
public:
    ColemakHangulState() {
        hic_ = hangul_ic_new("2");
        if (hic_) {
            hangul_ic_set_option(hic_, HANGUL_IC_OPTION_AUTO_REORDER, false);
            hangul_ic_set_option(hic_, HANGUL_IC_OPTION_NON_CHOSEONG_COMBI, false);
        }
    }

    ~ColemakHangulState() override {
        if (hic_) {
            hangul_ic_delete(hic_);
        }
    }

    HangulInputContext *hic() const { return hic_; }

private:
    HangulInputContext *hic_ = nullptr;
};

class ColemakHangulEngine final : public fcitx::InputMethodEngine {
public:
    explicit ColemakHangulEngine(fcitx::Instance *instance)
        : instance_(instance),
          factory_([](fcitx::InputContext &) { return new ColemakHangulState(); }) {
        instance_->inputContextManager().registerProperty("colemakHangulState",
                                                          &factory_);
    }

    void keyEvent(const fcitx::InputMethodEntry &,
                  fcitx::KeyEvent &keyEvent) override {
        if (keyEvent.isRelease()) {
            return;
        }

        auto *ic = keyEvent.inputContext();
        auto *state = ic->propertyFor(&factory_);
        auto *hic = state ? state->hic() : nullptr;
        if (!hic) {
            return;
        }

        const auto states = keyEvent.rawKey().states();
        const auto sym = keyEvent.key().sym();

        // Always pass through modifier-only keys and Ctrl/Alt/Super shortcuts untouched
        if (keyEvent.key().isModifier()) {
            return;
        }
        if (states.testAny(fcitx::KeyStates{fcitx::KeyState::Ctrl,
                                            fcitx::KeyState::Alt,
                                            fcitx::KeyState::Super})) {
            flush(ic, hic);
            return;
        }

        if (sym == FcitxKey_BackSpace) {
            if (!hangul_ic_is_empty(hic)) {
                hangul_ic_backspace(hic);
                updatePreedit(ic, hic);
                keyEvent.filterAndAccept();
            }
            return;
        }

        const int ascii = colemakDhToQwertyAscii(sym);
        if (ascii == 0) {
            flush(ic, hic);
            return;
        }

        const bool processed = hangul_ic_process(hic, ascii);
        const std::string committed = ucsToUtf8(hangul_ic_get_commit_string(hic));
        if (!committed.empty()) {
            ic->commitString(committed);
        }
        updatePreedit(ic, hic);

        if (processed) {
            keyEvent.filterAndAccept();
        }
    }

    void reset(const fcitx::InputMethodEntry &,
               fcitx::InputContextEvent &event) override {
        auto *ic = event.inputContext();
        auto *state = ic->propertyFor(&factory_);
        if (state && state->hic()) {
            flush(ic, state->hic());
        }
    }

    void deactivate(const fcitx::InputMethodEntry &entry,
                    fcitx::InputContextEvent &event) override {
        reset(entry, event);
    }

private:
    void updatePreedit(fcitx::InputContext *ic, HangulInputContext *hic) {
        const std::string preedit = ucsToUtf8(hangul_ic_get_preedit_string(hic));
        fcitx::Text text;
        if (!preedit.empty()) {
            text.append(preedit, fcitx::TextFormatFlag::Underline);
            text.setCursor(static_cast<int>(preedit.size()));
        }
        ic->inputPanel().setClientPreedit(text);
        ic->updatePreedit();
    }

    void flush(fcitx::InputContext *ic, HangulInputContext *hic) {
        if (hangul_ic_is_empty(hic)) {
            return;
        }
        const std::string flushed = ucsToUtf8(hangul_ic_flush(hic));
        if (!flushed.empty()) {
            ic->commitString(flushed);
        }
        updatePreedit(ic, hic);
    }

    fcitx::Instance *instance_;
    fcitx::FactoryFor<ColemakHangulState> factory_;
};

class ColemakHangulFactory final : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new ColemakHangulEngine(manager->instance());
    }
};

} // namespace

FCITX_ADDON_FACTORY_V2(colemakhangul, ColemakHangulFactory)
