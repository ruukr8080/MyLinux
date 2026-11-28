# .bash_profile

# Get the aliases and functions
if [ -f ~/.bashrc ]; then
    . ~/.bashrc
fi

# User specific environment and startup programs


# Added by Antigravity CLI installer
export PATH="/home/han/.local/bin:$PATH"

# Created by `pipx` on 2026-10-31 12:48:11
export PATH="$PATH:/home/han/.local/bin"
. "$HOME/.cargo/env"
