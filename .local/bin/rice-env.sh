# Unified Wayland / NVIDIA / DPI / Fcitx5 environment (41han, based on 41dev)

export GBM_BACKEND=nvidia-drm
export __GLX_VENDOR_LIBRARY_NAME=nvidia
export LIBVA_DRIVER_NAME=nvidia
export QT_QPA_PLATFORM=wayland
export QT_QPA_PLATFORMTHEME=kde
export QT_FONT_DPI=140
export GDK_DPI_SCALE=1.45
export GTK_USE_PORTAL=1
export MOZ_ENABLE_WAYLAND=1
export ELECTRON_OZONE_PLATFORM_HINT=auto

export XDG_CURRENT_DESKTOP=MangoWC:mango
export XDG_SESSION_TYPE=wayland

export XMODIFIERS=@im=fcitx
export QT_IM_MODULE=fcitx
export GTK_IM_MODULE=fcitx
export FCITX_ADDON_DIRS="/usr/lib64/fcitx5:$HOME/.local/lib/fcitx5"
