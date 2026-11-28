#include "keycodes.h"
#include "keymap_us.h"
#include QMK_KEYBOARD_H


enum layers {
    _BASE = 0,
    _NAV,
    _NUM,
    _SYM,
    _SYS,
    _41,
};

const key_override_t sft_bspc_esc_override =
    ko_make_basic(MOD_MASK_SHIFT, KC_BSPC, KC_ESC);

// , (KC_COMM)
const key_override_t gui_comm_grv_override =
    ko_make_basic(MOD_MASK_GUI, KC_COMM, KC_GRV);
const key_override_t lsft_comm_dquo_override =
    ko_make_basic(MOD_BIT(KC_LSFT), KC_COMM, KC_DQUO);
const key_override_t rsft_comm_quot_override =
    ko_make_basic(MOD_BIT(KC_RSFT), KC_COMM, KC_QUOT);

// . (KC_DOT)
const key_override_t lalt_dot_lcbr_override =
    ko_make_basic(MOD_BIT(KC_LALT), KC_DOT, KC_LCBR);
const key_override_t ralt_dot_rcbr_override =
    ko_make_basic(MOD_BIT(KC_RALT), KC_DOT, KC_RCBR);
const key_override_t lctl_dot_lbrc_override =
    ko_make_basic(MOD_BIT(KC_LCTL), KC_DOT, KC_LBRC);
const key_override_t rctl_dot_rbrc_override =
    ko_make_basic(MOD_BIT(KC_RCTL), KC_DOT, KC_RBRC);
const key_override_t lsft_dot_lprn_override =
    ko_make_basic(MOD_BIT(KC_LSFT), KC_DOT, KC_LPRN);
const key_override_t rsft_dot_rprn_override =
    ko_make_basic(MOD_BIT(KC_RSFT), KC_DOT, KC_RPRN);
const key_override_t lgui_dot_lt_override =
    ko_make_basic(MOD_BIT(KC_LGUI), KC_DOT, KC_LT);
const key_override_t rgui_dot_gt_override =
    ko_make_basic(MOD_BIT(KC_RGUI), KC_DOT, KC_GT);

const key_override_t *key_overrides[] = {
    &sft_bspc_esc_override,
    &gui_comm_grv_override,
    &lsft_comm_dquo_override,
    &rsft_comm_quot_override,
    &lalt_dot_lcbr_override,
    &ralt_dot_rcbr_override,
    &lctl_dot_lbrc_override,
    &rctl_dot_rbrc_override,
    &lsft_dot_lprn_override,
    &rsft_dot_rprn_override,
    &lgui_dot_lt_override,
    &rgui_dot_gt_override,
};

enum custom_keycodes {
    TH_LALT = SAFE_RANGE,
    TH_RALT,
    CMB_COMM_DOT,
    CMB_DOT_COLN,
};

const uint16_t PROGMEM comm_dot_combo[] = {KC_COMM, KC_DOT, COMBO_END};
const uint16_t PROGMEM dot_coln_combo[] = {KC_DOT, KC_COLN, COMBO_END};
const uint16_t PROGMEM equal_minus_combo[] = {KC_MINUS, KC_EQL, COMBO_END};

combo_t key_combos[] = {
    COMBO(comm_dot_combo, CMB_COMM_DOT),
    COMBO(dot_coln_combo, CMB_DOT_COLN),
    COMBO(equal_minus_combo, KC_QUES),
};

static uint8_t  gui_both_combo     = 0;
static bool     lgui_held          = false;
static bool     lgui_solo          = false;
static bool     lgui_with_rsft     = false;
static bool     ctrl_by_rsft_lsft  = false;
static bool     lgui_tap_pending   = false;
static uint16_t lgui_press_timer   = 0;
static uint16_t lgui_tap_timer     = 0;
static bool     ent_swallowed      = false;
static bool     rgui_held          = false;
static bool     rgui_solo          = false;
static bool     rgui_with_lsft     = false;
static bool     rgui_tap_pending   = false;
static uint16_t rgui_timer         = 0;
static uint16_t rgui_tap_timer     = 0;
static bool     lsft_held          = false;
static bool     rsft_held          = false;
static bool     lsft_rsft_combo    = false;
static bool     lalt_held          = false;
static bool     lalt_solo          = false;
static bool     lalt_with_rsft     = false;
static uint16_t lalt_timer         = 0;
static bool     ralt_solo          = false;
static bool     ralt_bspc_active   = false;
static bool     rctl_with_lalt     = false;
static bool     rctl_with_lctl     = false;
static bool     lctl_held          = false;
static bool     lctl_solo          = false;
static bool     lctl_tap_pending   = false;
static uint16_t lctl_press_timer   = 0;
static uint16_t lctl_tap_timer     = 0;
static bool     rctl_solo          = false;
static bool     rctl_tap_pending   = false;
static uint16_t rctl_tap_timer     = 0;
static uint16_t ralt_timer         = 0;
static uint16_t rctl_timer         = 0;
static uint8_t  other_keys_held    = 0;
static bool     nav_by_lalt        = false;
static bool     ralt_swallowed     = false;
static bool     rsft_num_swallowed = false;
static bool     rgb_boot_done      = false;
static uint32_t rgb_boot_timer     = 0;
static bool     layout_select_mode = false;
static bool     gui_arrow_alt      = false;
static bool     gui_arrow_ctl      = false;
static bool     gui_arrow_sft      = false;

static void toggle_kor_en(void) {
    tap_code(KC_LNG1);
}

static void enter_layout_select_mode(void) {
    layout_select_mode = true;
    rgb_matrix_enable_noeeprom();
    rgb_matrix_mode_noeeprom(RGB_MATRIX_SOLID_COLOR);
    rgb_matrix_sethsv_noeeprom(0, 0, 0);
}

static void exit_layout_select_mode(void) {
    if (!layout_select_mode) {
        return;
    }
    layout_select_mode = false;
    if (rgb_boot_done) {
        rgb_matrix_disable_noeeprom();
    } else {
        rgb_matrix_sethsv_noeeprom(HSV_CYAN);
    }
}

void keyboard_post_init_user(void) {
    rgb_matrix_enable_noeeprom();
    rgb_matrix_mode_noeeprom(RGB_MATRIX_SOLID_COLOR);
    rgb_matrix_sethsv_noeeprom(HSV_CYAN);
    rgb_boot_timer = timer_read32();
}

void housekeeping_task_user(void) {
    if (!rgb_boot_done && timer_elapsed32(rgb_boot_timer) >= 5000) {
        rgb_boot_done = true;
        if (!layout_select_mode) {
            rgb_matrix_disable_noeeprom();
        }
    }
}

bool get_permissive_hold(uint16_t keycode, keyrecord_t *record) {
    switch (keycode) {
        case RSFT_T(KC_SPC):
            return true;
        default:
            return false;
    }
}

bool get_hold_on_other_key_press(uint16_t keycode, keyrecord_t *record) {
    switch (keycode) {
        case RSFT_T(KC_SPC):
            return lsft_held;
        default:
            return false;
    }
}

bool process_record_user(uint16_t keycode, keyrecord_t *record) {
    if (keycode != KC_RGUI && record->event.pressed) {
        rgui_solo        = false;
        rgui_tap_pending = false;
    }
    if (keycode != KC_LGUI && record->event.pressed) {
        lgui_solo        = false;
        lgui_tap_pending = false;
    }
    if (keycode != TH_LALT && lalt_held && record->event.pressed) {
        lalt_solo = false;
    }
    if (keycode != TH_RALT) {
        if (record->event.pressed) {
            other_keys_held++;
        } else if (other_keys_held > 0) {
            other_keys_held--;
        }
        ralt_solo = false;
    }
    if (keycode != KC_LCTL && record->event.pressed) {
        lctl_solo        = false;
        lctl_tap_pending = false;
    }
    if (keycode != KC_RCTL && record->event.pressed) {
        rctl_solo        = false;
        rctl_tap_pending = false;
        if (rctl_with_lalt) {
            rctl_with_lalt = false;
            register_code(KC_RCTL);
        }
        if (rctl_with_lctl) {
            rctl_with_lctl = false;
            register_code(KC_RCTL);
        }
    }

    switch (keycode) {
        case KC_VOLD:
        case KC_VOLU:
            if (record->event.pressed) {
                uint8_t mods = get_mods();
                clear_mods();
                send_keyboard_report();
                register_code(keycode);
                set_mods(mods);
            } else {
                unregister_code(keycode);
            }
            return false;

        case KC_LGUI:
            if (record->event.pressed) {
                lgui_held = true;
                if (rgui_held) {
                    gui_both_combo   = 2;
                    lgui_solo        = false;
                    lgui_with_rsft   = false;
                    lgui_tap_pending = false;
                    unregister_code(KC_RGUI);
                    tap_code16(G(KC_N));
                    enter_layout_select_mode();
                    return false;
                }
                lgui_solo        = true;
                lgui_with_rsft   = rsft_held && !lsft_rsft_combo;
                lgui_press_timer = timer_read();
            } else {
                lgui_held = false;
                if (gui_both_combo != 0) {
                    lgui_solo        = false;
                    lgui_with_rsft   = false;
                    lgui_tap_pending = false;
                    if (!rgui_held) {
                        gui_both_combo = 0;
                    }
                    return false;
                }
                if (lgui_solo && timer_elapsed(lgui_press_timer) < 200) {
                    lgui_solo = false;
                    if ((rsft_held || lgui_with_rsft) && !lsft_rsft_combo) {
                        lgui_with_rsft   = false;
                        lgui_tap_pending = false;
                        unregister_code(KC_LGUI);
                        if (rsft_held) {
                            tap_code(KC_ENT);
                        } else {
                            tap_code16(S(KC_ENT));
                        }
                        return false;
                    }
                    lgui_with_rsft = false;
                    if (lgui_tap_pending && timer_elapsed(lgui_tap_timer) < 300) {
                        lgui_tap_pending = false;
                        unregister_code(KC_LGUI);
                        tap_code(KC_F15);
                        return false;
                    }
                    lgui_tap_pending = true;
                    lgui_tap_timer   = timer_read();
                } else {
                    lgui_solo        = false;
                    lgui_with_rsft   = false;
                    lgui_tap_pending = false;
                }
            }
            return true;

        case KC_ENT:
            if (rgui_held) {
                if (record->event.pressed) {
                    ent_swallowed = true;
                    rgui_solo     = false;
                    unregister_code(KC_RGUI);
                    tap_code(KC_F18);
                } else if (ent_swallowed) {
                    ent_swallowed = false;
                }
                return false;
            }
            if (!record->event.pressed && ent_swallowed) {
                ent_swallowed = false;
                return false;
            }
            return true;

        case KC_LSFT:
            if (record->event.pressed) {
                lsft_held = true;
                if (rsft_held) {
                    lsft_rsft_combo   = true;
                    ctrl_by_rsft_lsft = true;
                    unregister_code(KC_RSFT);
                    register_code(KC_LCTL);
                    return false;
                }
            } else {
                lsft_held = false;
                if (IS_LAYER_ON(_NUM)) {
                    layer_off(_NUM);
                    lsft_rsft_combo = false;
                    return false;
                }
                if (ctrl_by_rsft_lsft) {
                    if (!rsft_held) {
                        ctrl_by_rsft_lsft = false;
                        lsft_rsft_combo   = false;
                        unregister_code(KC_LCTL);
                    }
                    return false;
                }
                if (lsft_rsft_combo) {
                    layer_off(_NUM);
                    lsft_rsft_combo = false;
                    return false;
                }
            }
            return true;

        case RSFT_T(KC_SPC):
            if (!record->event.pressed && rsft_num_swallowed) {
                rsft_num_swallowed = false;
                return false;
            }
            if (IS_LAYER_ON(_NUM)) {
                if (record->event.pressed) {
                    if (record->tap.count == 0) {
                        rsft_held = true;
                    }
                } else {
                    rsft_held = false;
                }
                return true;
            }
            if (record->event.pressed) {
                if (lsft_held) {
                    lsft_rsft_combo    = true;
                    rsft_num_swallowed = true;
                    unregister_code(KC_LSFT);
                    layer_on(_NUM);
                    return false;
                }
                if (record->tap.count > 0) {
                    return true;
                }
                rsft_held = true;
            } else if (rsft_held) {
                rsft_held = false;
                if (ctrl_by_rsft_lsft) {
                    ctrl_by_rsft_lsft = false;
                    lsft_rsft_combo   = false;
                    unregister_code(KC_LCTL);
                    return false;
                }
            }
            return true;

        case KC_UP:
        case KC_DOWN:
            if (record->event.pressed) {
                if (rgui_held) {
                    if (lsft_held || rsft_held) {
                        // RGUI + Shift + Up/Down -> SUPER,Up/Down (tile focus up/down)
                        uint8_t sft = get_mods() & MOD_MASK_SHIFT;
                        del_mods(MOD_MASK_SHIFT);
                        register_code(keycode);
                        add_mods(sft);
                    } else {
                        // RGUI + Up/Down -> SUPER+ALT,Up/Down (workspace only)
                        gui_arrow_alt = true;
                        register_code(KC_LALT);
                        register_code(keycode);
                    }
                    return false;
                }
                if (lgui_held) {
                    if (lalt_held) {
                        // LGUI + Alt + Up/Down -> SUPER+SHIFT,Up/Down (send tile to adjacent ws)
                        gui_arrow_sft = true;
                        unregister_code(KC_LALT);
                        register_code(KC_LSFT);
                        register_code(keycode);
                    } else {
                        // LGUI (+ Shift) + Up/Down -> SUPER+CTRL(+SHIFT),Up/Down (move/resize tile)
                        gui_arrow_ctl = true;
                        register_code(KC_LCTL);
                        register_code(keycode);
                    }
                    return false;
                }
            } else {
                if (gui_arrow_alt) {
                    gui_arrow_alt = false;
                    unregister_code(keycode);
                    unregister_code(KC_LALT);
                    return false;
                }
                if (gui_arrow_sft) {
                    gui_arrow_sft = false;
                    unregister_code(keycode);
                    unregister_code(KC_LSFT);
                    if (lalt_held) {
                        register_code(KC_LALT);
                    }
                    return false;
                }
                if (gui_arrow_ctl) {
                    gui_arrow_ctl = false;
                    unregister_code(keycode);
                    unregister_code(KC_LCTL);
                    return false;
                }
            }
            return true;

        case KC_LEFT:
        case KC_RIGHT:
            if (record->event.pressed) {
                if (lgui_held) {
                    // LGUI (+ Shift) + Left/Right -> SUPER+CTRL(+SHIFT),Left/Right (move/resize tile)
                    gui_arrow_ctl = true;
                    register_code(KC_LCTL);
                    register_code(keycode);
                    return false;
                }
            } else if (gui_arrow_ctl) {
                gui_arrow_ctl = false;
                unregister_code(keycode);
                unregister_code(KC_LCTL);
                return false;
            }
            return true;

        case KC_RGUI:
            if (record->event.pressed) {
                rgui_held = true;
                if (lgui_held) {
                    gui_both_combo   = 1;
                    rgui_solo        = false;
                    rgui_with_lsft   = false;
                    rgui_tap_pending = false;
                    unregister_code(KC_LGUI);
                    tap_code(KC_F18);
                    return false;
                }
                rgui_solo      = true;
                rgui_with_lsft = lsft_held && !lsft_rsft_combo;
                rgui_timer     = timer_read();
            } else {
                rgui_held = false;
                if (gui_both_combo != 0) {
                    rgui_solo        = false;
                    rgui_with_lsft   = false;
                    rgui_tap_pending = false;
                    if (!lgui_held) {
                        gui_both_combo = 0;
                    }
                    return false;
                }
                if (rgui_solo && timer_elapsed(rgui_timer) < 200) {
                    rgui_solo = false;
                    if ((lsft_held || rgui_with_lsft) && !lsft_rsft_combo) {
                        rgui_with_lsft   = false;
                        rgui_tap_pending = false;
                        unregister_code(KC_RGUI);
                        if (lsft_held) {
                            unregister_code(KC_LSFT);
                            tap_code(KC_ENT);
                            register_code(KC_LSFT);
                        } else {
                            tap_code(KC_ENT);
                        }
                        return false;
                    }
                    rgui_with_lsft = false;
                    if (rgui_tap_pending && timer_elapsed(rgui_tap_timer) < 300) {
                        rgui_tap_pending = false;
                        unregister_code(KC_RGUI);
                        tap_code(KC_F16);
                        return false;
                    }
                    rgui_tap_pending = true;
                    rgui_tap_timer   = timer_read();
                } else {
                    rgui_solo        = false;
                    rgui_with_lsft   = false;
                    rgui_tap_pending = false;
                }
            }
            return true;

        case TH_LALT:
            if (record->event.pressed) {
                lalt_held      = true;
                lalt_solo      = true;
                lalt_with_rsft = rsft_held && !lsft_rsft_combo;
                lalt_timer     = timer_read();
                register_code(KC_LALT);
            } else {
                lalt_held = false;
                if (nav_by_lalt) {
                    nav_by_lalt    = false;
                    lalt_solo      = false;
                    lalt_with_rsft = false;
                    layer_off(_NAV);
                    unregister_code(KC_LALT);
                    return false;
                }
                if (lalt_solo && (rsft_held || lalt_with_rsft) && !lsft_rsft_combo && timer_elapsed(lalt_timer) < 200) {
                    lalt_solo      = false;
                    lalt_with_rsft = false;
                    unregister_code(KC_LALT);
                    if (rsft_held) {
                        unregister_code(KC_RSFT);
                        tap_code(KC_DEL);
                        register_code(KC_RSFT);
                    } else {
                        tap_code(KC_DEL);
                    }
                    exit_layout_select_mode();
                    return false;
                }
                lalt_solo      = false;
                lalt_with_rsft = false;
                unregister_code(KC_LALT);
            }
            return false;

        case TH_RALT:
            if (record->event.pressed) {
                ralt_solo  = (other_keys_held == 0);
                ralt_timer = timer_read();
                if (lalt_held) {
                    ralt_solo   = false;
                    nav_by_lalt = true;
                    unregister_code(KC_LALT);
                    layer_on(_NAV);
                    return false;
                }
                if (lsft_held && !lsft_rsft_combo) {
                    ralt_solo        = false;
                    ralt_bspc_active = true;
                    unregister_code(KC_LSFT);
                    register_code(KC_BSPC);
                    return false;
                }
                register_code(KC_RALT);
            } else {
                if (ralt_bspc_active) {
                    ralt_bspc_active = false;
                    unregister_code(KC_BSPC);
                    if (lsft_held) {
                        register_code(KC_LSFT);
                    }
                    return false;
                }
                if (nav_by_lalt) {
                    if (!lalt_held) {
                        nav_by_lalt = false;
                        layer_off(_NAV);
                    }
                    ralt_solo = false;
                    return false;
                }
                if (ralt_solo && timer_elapsed(ralt_timer) < 200) {
                    ralt_solo = false;
                    unregister_code(KC_RALT);
                    toggle_kor_en();
                    return false;
                }
                ralt_solo = false;
                unregister_code(KC_RALT);
            }
            return false;

        case CMB_COMM_DOT:
            if (record->event.pressed) {
                if (lsft_held || rsft_held) {
                    uint8_t mods = get_mods();
                    clear_mods();
                    tap_code16(KC_EXLM);
                    set_mods(mods);
                } else {
                    tap_code16(KC_QUES);
                }
            }
            return false;

        case CMB_DOT_COLN:
            if (record->event.pressed) {
                if (lsft_held || rsft_held) {
                    uint8_t mods = get_mods();
                    clear_mods();
                    tap_code16(KC_PIPE);
                    set_mods(mods);
                } else {
                    tap_code(KC_SCLN);
                }
            }
            return false;

        case KC_COLN:
            if (record->event.pressed) {
                if (lsft_held || rsft_held) {
                    uint8_t mods = get_mods();
                    clear_mods();
                    tap_code16(KC_TILD);
                    set_mods(mods);
                    return false;
                }
                if (lgui_held || rgui_held) {
                    uint8_t mods = get_mods();
                    clear_mods();
                    tap_code(KC_SLSH);
                    set_mods(mods);
                    return false;
                }
            }
            return true;

        case KC_LCTL:
            if (record->event.pressed) {
                lctl_held        = true;
                lctl_solo        = true;
                lctl_press_timer = timer_read();
            } else {
                lctl_held = false;
                if (lctl_solo && timer_elapsed(lctl_press_timer) < 200) {
                    lctl_solo = false;
                    if (lctl_tap_pending && timer_elapsed(lctl_tap_timer) < 300) {
                        lctl_tap_pending = false;
                        unregister_code(KC_LCTL);
                        tap_code16(C(KC_C));
                        return false;
                    }
                    lctl_tap_pending = true;
                    lctl_tap_timer   = timer_read();
                } else {
                    lctl_solo        = false;
                    lctl_tap_pending = false;
                }
            }
            return true;

        case KC_RCTL:
            if (record->event.pressed) {
                rctl_timer = timer_read();
                if (lctl_held) {
                    rctl_with_lctl   = true;
                    rctl_solo        = false;
                    rctl_tap_pending = false;
                    return false;
                }
                if (lalt_held) {
                    rctl_with_lalt   = true;
                    rctl_solo        = false;
                    rctl_tap_pending = false;
                    return false;
                }
                rctl_solo = true;
            } else {
                if (rctl_with_lctl) {
                    rctl_with_lctl = false;
                    if (timer_elapsed(rctl_timer) < 200) {
                        if (lctl_held) {
                            tap_code(KC_A);
                        } else {
                            tap_code16(C(KC_A));
                        }
                    }
                    return false;
                }
                if (rctl_with_lalt) {
                    rctl_with_lalt = false;
                    if (timer_elapsed(rctl_timer) < 200) {
                        if (lalt_held) {
                            unregister_code(KC_LALT);
                        }
                        tap_code16(C(KC_V));
                        if (lalt_held) {
                            register_code(KC_LALT);
                        }
                    }
                    return false;
                }
                if (rctl_solo && timer_elapsed(rctl_timer) < 200) {
                    rctl_solo = false;
                    if (rctl_tap_pending && timer_elapsed(rctl_tap_timer) < 300) {
                        rctl_tap_pending = false;
                        unregister_code(KC_RCTL);
                        tap_code16(C(KC_V));
                        return false;
                    }
                    rctl_tap_pending = true;
                    rctl_tap_timer   = timer_read();
                } else {
                    rctl_solo        = false;
                    rctl_tap_pending = false;
                }
            }
            return true;

        case KC_LALT:
            if (record->event.pressed) {
                lalt_held = true;
            } else {
                lalt_held = false;
                if (nav_by_lalt) {
                    nav_by_lalt = false;
                    layer_off(_NAV);
                    return false;
                }
            }
            return true;

        case KC_RALT:
            if (record->event.pressed) {
                if (lalt_held && !nav_by_lalt) {
                    nav_by_lalt    = true;
                    ralt_swallowed = true;
                    unregister_code(KC_LALT);
                    layer_on(_NAV);
                    return false;
                }
            } else if (ralt_swallowed) {
                ralt_swallowed = false;
                return false;
            }
            return true;

        case KC_ESC:
        case KC_T:
        case KC_S:
        case KC_C:
        case KC_G:
        case KC_M:
        case KC_K:
        case KC_R:
        case KC_D:
        case KC_F:
            if (layout_select_mode && record->event.pressed) {
                exit_layout_select_mode();
            }
            return true;

        default:
            break;
    }
    return true;
}

bool rgb_matrix_indicators_user(void) {
    if (layout_select_mode) {
        rgb_matrix_set_color_all(0, 0, 0);
        static const uint8_t layout_keys[][2] = {
            {0, 2}, // F
            {1, 1}, // R
            {1, 2}, // S
            {1, 3}, // T
            {1, 4}, // G
            {2, 2}, // C
            {2, 3}, // D
            {5, 4}, // M
            {6, 3}, // K
        };
        for (uint8_t i = 0; i < sizeof(layout_keys) / sizeof(layout_keys[0]); i++) {
            uint8_t led = g_led_config.matrix_co[layout_keys[i][0]][layout_keys[i][1]];
            if (led != NO_LED) {
                rgb_matrix_set_color(led, 45, 50, 0);
            }
        }
    }
    return false;
}


#ifdef SWAP_HANDS_ENABLE
const keypos_t PROGMEM hand_swap_config[MATRIX_ROWS][MATRIX_COLS] = {
    // Left -> Right
    {{0, 4}, {1, 4}, {2, 4}, {3, 4}, {4, 4}, {5, 4}, {6, 4}},
    {{0, 5}, {1, 5}, {2, 5}, {3, 5}, {4, 5}, {5, 5}, {6, 5}},
    {{0, 6}, {1, 6}, {2, 6}, {3, 6}, {4, 6}, {5, 6}, {6, 6}},
    {{0, 7}, {1, 7}, {2, 7}, {3, 7}, {4, 7}, {5, 7}, {6, 7}},
    // Right -> Left
    {{0, 0}, {1, 0}, {2, 0}, {3, 0}, {4, 0}, {5, 0}, {6, 0}},
    {{0, 1}, {1, 1}, {2, 1}, {3, 1}, {4, 1}, {5, 1}, {6, 1}},
    {{0, 2}, {1, 2}, {2, 2}, {3, 2}, {4, 2}, {5, 2}, {6, 2}},
    {{0, 3}, {1, 3}, {2, 3}, {3, 3}, {4, 3}, {5, 3}, {6, 3}},
};
#endif

const uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {
    [_BASE] = LAYOUT_split_3x6_3_ex2(  // SH_MON

        KC_Q            , KC_W            , KC_F            , KC_P     , KC_B     ,   KC_UP           , KC_ESC   , KC_ENT            ,  KC_RIGHT         , KC_J      , KC_L            , KC_U            , KC_Y         ,  KC_O , //  :
        KC_A            , KC_R            , KC_S            , KC_T      , KC_G     , KC_DOWN    , KC_RALT , KC_TAB          ,  KC_LEFT           , KC_M     , KC_N         , KC_E            , KC_I            ,   KC_COLN   ,
        KC_Z            , KC_X            , KC_C            , KC_D     , KC_V      , KC_LCTL                                                         , KC_RCTL      , KC_V       , KC_K         , KC_H            , KC_COMM    , KC_DOT   ,  //  ~   ,
                                                                TH_LALT    ,   KC_LSFT            ,  KC_LGUI                                       , KC_RGUI    , RSFT_T(KC_SPC)       ,  TH_RALT
  ),// v 븉 커맨드용 / kc fix ent / 리버서  뉴싶  /
     // [_NUM] 좌싶 홀드 우싶타 :  숫자 / F1~F12 /             KC_TAB             KC_DEL
    [_NUM] = LAYOUT_split_3x6_3_ex2(
       KC_F11  , KC_F12 , KC_VOLD  , KC_VOLU  , KC_MPLY  , KC_UP   , _______  , KC_TAB       , KC_RIGHT    , KC_7      , KC_8   , KC_9     , KC_0      , KC_PRINT_SCREEN   ,
       KC_F6    , KC_F7     , KC_F8    , KC_F9   , KC_F10  , KC_DOWN     , _______  ,  _______    , KC_LEFT    , KC_4      , KC_5   , KC_6   , KC_QUOTE    ,   KC_GRV    ,
        KC_F1   , KC_F2    , KC_F3      , KC_F4    , KC_F5   , KC_LCTL                                                     , KC_RCTL      , KC_1      , KC_2   , KC_3   , KC_MINS      ,   KC_EQL      ,
                                                           _______         , _______     , _______                                     , KC_ENT      , RSFT_T (KC_SPC)     , KC_BSPC
    ),

    // [_SYM] 기호 (RShift 홀드 + LShift 타 )
    [_SYM] = LAYOUT_split_3x6_3_ex2(
          _______         , _______         , _______         , _______         , _______        , _______         , _______         , _______         , _______        , _______         , _______         , _______         , _______             , _______        ,
        _______         , KC_LBRC         , KC_LCBR         , KC_LPRN         , KC_LT           , _______         , _______         , _______         , _______         , KC_GT           , KC_RPRN         , KC_RCBR         , KC_RBRC         , _______        ,
        _______         , _______         , _______         , _______         , _______         , _______                                                         , _______         , KC_QUES         , _______         , _______         , _______         , _______        ,
        _______         , _______         , _______                                                                                                                                             , _______         , _______         , KC_BSPC
    ),

    // [_41] 41키 전용 레이어 (LCTL + RCTL 동시 홀드)
    [_41] = LAYOUT_split_3x6_3_ex2(
        XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX   , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         ,  S(G(KC_UP))          , S(G(KC_DOWN))            , S(G(KC_LEFT))     , S(G(KC_RIGHT))           , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         ,   XXXXXXX                                                    , XXXXXXX , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        _______         , _______         , _______                                                                                                                                             , _______         , _______         , _______
    ),
    // [_NAV] nav
    [_NAV] = LAYOUT_split_3x6_3_ex2(
        _______          , _______         , _______         , _______          , _______                , _______         , _______           , _______        , _______               , _______      , MS_UP    , MS_WHLU       , _______         , _______         ,
        _______         , _______           , _______            , MS_BTN2      , MS_BTN1       , G(MS_WHLU)        , G(MS_WHLD)      , MS_BTN4    ,  MS_BTN5   , MS_LEFT         , MS_DOWN         , MS_RGHT  , MS_WHLD  , G(KC_HOME)     ,
        _______         , _______         , _______         , _______         , _______         , _______                                                                         , _______      , _______    , _______      , _______   , _______   , G(KC_END)      ,
        _______            , MS_BTN2      , MS_BTN1                                                                                                                                                     , KC_RGUI   , _______            ,  KC_RCTL
    ),

    // [_SYS] 시스템 / 부트로더 / RGB
    [_SYS] = LAYOUT_split_3x6_3_ex2(
        QK_BOOT         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , TO(_BASE)       , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        RM_TOGG         , RM_HUEU         , RM_SATU         , RM_VALU         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        RM_NEXT         , RM_HUED         , RM_SATD         , RM_VALD         , XXXXXXX         , XXXXXXX                                                                           , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX         , XXXXXXX        ,
        _______         , _______         , _______                                                                                                                                             , _______         , _______         , _______
    ),
};
