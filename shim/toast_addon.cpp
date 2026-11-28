#include <fcitx-utils/eventdispatcher.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/event.h>
#include <fcitx/inputcontext.h>
#include <fcitx/instance.h>
#include <cstdlib>
#include <memory>
#include <string>

extern "C" {
using ToastCallback = void (*)(void *, const char *);
void fcitx5_rust_toast_start(void *ctx, ToastCallback cb);
void fcitx5_rust_toast_stop();
}

namespace {

class ToastAddon final : public fcitx::AddonInstance {
public:
    explicit ToastAddon(fcitx::Instance *instance) : instance_(instance) {
        fcitx5_rust_toast_start(this, &ToastAddon::onToastFromRust);
        imHandler_ = instance_->watchEvent(
            fcitx::EventType::InputContextSwitchInputMethod,
            fcitx::EventWatcherPhase::Default,
            [this](fcitx::Event &event) {
                auto &sw = static_cast<fcitx::InputContextSwitchInputMethodEvent &>(event);
                auto *ic = sw.inputContext();
                if (!ic || !ic->hasFocus()) {
                    return;
                }
                const auto im = instance_->inputMethod(ic);
                const std::string label = (im == "colemakhangul") ? "한글" : "ENG";
                instance_->showCustomInputMethodInformation(ic, label);
            });
    }

    ~ToastAddon() override { fcitx5_rust_toast_stop(); }

    void scheduleToast(std::string msg) {
        instance_->eventDispatcher().schedule([this, text = std::move(msg)]() {
            auto *ic = instance_->lastFocusedInputContext();
            if (ic && ic->hasFocus()) {
                instance_->showCustomInputMethodInformation(ic, text);
            } else {
                std::string cmd =
                    "RICE_SHELL=\"$(command -v rice-shell || printf '%s' \"$HOME/.local/bin/rice-shell\")\"; "
                    "[ -x \"$RICE_SHELL\" ] || RICE_SHELL=\"$HOME/.rice-dev/bin/rice-shell\"; "
                    "\"$RICE_SHELL\" ipc toast \"" + text + "\" >/dev/null 2>&1 &";
                std::system(cmd.c_str());
            }
        });
    }

private:
    static void onToastFromRust(void *ctx, const char *msg) {
        if (!ctx || !msg) {
            return;
        }
        auto *self = static_cast<ToastAddon *>(ctx);
        self->scheduleToast(std::string(msg));
    }

    fcitx::Instance *instance_;
    std::unique_ptr<fcitx::HandlerTableEntry<fcitx::EventHandler>> imHandler_;
};

class ToastFactory final : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new ToastAddon(manager->instance());
    }
};

} // namespace

FCITX_ADDON_FACTORY_V2(toast, ToastFactory)
