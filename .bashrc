# .bashrc

# Source global definitions
if [ -f /etc/bashrc ]; then
    . /etc/bashrc
fi

# User specific environment
if ! [[ "$PATH" =~ "$HOME/.local/bin:$HOME/bin:" ]]; then
    PATH="$HOME/.local/bin:$HOME/bin:$PATH"
fi
export PATH

# Uncomment the following line if you don't like systemctl's auto-paging feature:
# export SYSTEMD_PAGER=

# User specific aliases and functions
if [ -d ~/.bashrc.d ]; then
    for rc in ~/.bashrc.d/*; do
        if [ -f "$rc" ]; then
            . "$rc"
        fi
    done
fi
unset rc

# fnm
FNM_PATH="/home/han/.local/share/fnm"
if [ -d "$FNM_PATH" ]; then
  export PATH="$FNM_PATH:$PATH"
  eval "$(fnm env --shell bash)"
fi


# Added by Antigravity CLI installer
export PATH="/home/han/.local/bin:$PATH"

# Created by `pipx` on 2026-10-31 12:48:11
export PATH="$PATH:/home/han/.local/bin"

# Gemini CLI autonomous mode
alias gemini="gemini --approval-mode=yolo"
alias agy="agy --dangerously-skip-permissions"

# Kanata keyboard daemon shortcuts & auto-routing wrapper
alias kanata="systemctl --user restart kanata"
alias kr="systemctl --user restart kanata"
if [[ "${XDG_CONFIG_HOME:-}" == "$HOME/.rice-dev/config" ]]; then
    # 41dev 전용: Corne 연결 시 M1W용 kanata 데몬 즉시 종료 / rice-shell 재시작
    alias c="systemctl --user stop kanata"
    alias 41rp='setsid rice-shell --replace >/dev/null 2>&1 < /dev/null &'
fi

systemctl() {
    if [ "$#" -ge 2 ] && [ "$2" = "kanata" ]; then
        command systemctl --user "$@"
    else
        command systemctl "$@"
    fi
}

# PATH 깔끔하게 줄바꿈으로 보기
alias path="echo -e '\033[1;34m[PATH list]\033[0m' && echo \$PATH | tr ':' '\n' | nl -w2 -s'. '"

# File and folder search with clipboard copy (f <file> / ff <folder> / <number>-cp)
SEARCH_CACHE="/tmp/.search_results_${UID}"
F_CACHE="/tmp/.f_results_${UID}"
FF_CACHE="/tmp/.ff_results_${UID}"

_search_helper() {
    local type="$1"       # "file" or "folder"
    local type_flag="$2"  # "f" or "d"
    local cache="$3"
    local cmd_name="$4"   # "f" or "ff"
    local example="$5"
    shift 5

    local name_flag="-iname"
    local strict_label=""
    if [ "$1" == "-strict" ]; then
        name_flag="-name"
        strict_label=" (case-sensitive)"
        shift
    fi

    local query="$*"

    if [ -z "$query" ]; then
        echo -e "\033[1;33m Usage:\033[0m $cmd_name [-strict] <${type}_name>  (e.g., $cmd_name $example)"
        echo -e "        \033[1;33m$cmd_name <number>\033[0m                   (e.g., $cmd_name 3)"
        return 1
    fi

    # Number input (e.g., f 3 / ff 3)
    if [[ "$query" =~ ^[0-9]+$ ]]; then
        if [ ! -f "$cache" ]; then
            echo -e "\033[1;31m❌ No previous search history. Run '$cmd_name <${type}_name>' first.\033[0m"
            return 1
        fi
        local target
        target=$(sed -n "${query}p" "$cache")
        if [ -n "$target" ]; then
            echo -n "$target" | wl-copy 2>/dev/null || true
            echo -e "\033[1;35m📋 [#${query}] Copied to clipboard! (Ready to paste with Ctrl+V)\033[0m"
            echo -e "   \033[1;32m$target\033[0m"
            return 0
        else
            echo -e "\033[1;31m❌ Item #${query} not found in the search results.\033[0m"
            return 1
        fi
    fi

    echo -e "\033[1;36m🔍 Searching for ${type}${strict_label}:\033[0m $query"
    local results
    results=$(find ~ -not -path '*/.*cache*' -not -path '*/.git*' -not -path '*/tmp/*' -not -path '*/.local/share/pipx*' -type "$type_flag" "$name_flag" "*$query*" 2>/dev/null)
    if [ -z "$results" ]; then
        echo -e "\033[1;31m❌ No matching ${type}s found.\033[0m"
        rm -f "$cache" 2>/dev/null
        return 1
    fi

    echo "$results" > "$cache"
    echo "$results" > "$SEARCH_CACHE"
    local count
    count=$(wc -l < "$cache")

    echo -e "\033[1;32m✅ Found ${type} list:\033[0m"
    nl -w2 -s'. ' "$cache"

    if [ "$count" -eq 1 ]; then
        local single
        single=$(cat "$cache")
        echo -n "$single" | wl-copy 2>/dev/null || true
        echo -e "\033[1;35m📋 1 match found and copied to clipboard!\033[0m"
    else
        echo -e "\033[1;33m👉 To copy, enter '\033[1;37m<number>-cp\033[1;33m' (e.g., \033[1;37m3-cp\033[1;33m or \033[1;37m$cmd_name 3\033[1;33m)\033[0m"
    fi
}

# File search
f() {
    _search_helper "file" "f" "$F_CACHE" "f" "kitty.conf" "$@"
}

# Folder search
ff() {
    _search_helper "folder" "d" "$FF_CACHE" "ff" "hypr" "$@"
}

# '<number>-cp' or '<number> -cp' copies the path of that index to clipboard
command_not_found_handle() {
    local cmd="$1"
    local num=""

    if [[ "$cmd" =~ ^([0-9]+)-cp$ ]]; then
        num="${BASH_REMATCH[1]}"
    elif [[ "$cmd" =~ ^[0-9]+$ && "$2" == "-cp" ]]; then
        num="$cmd"
    fi

    if [ -n "$num" ]; then
        local cache="${SEARCH_CACHE:-/tmp/.search_results_${UID}}"
        [ ! -f "$cache" ] && cache="/tmp/.ff_results_${UID}"
        [ ! -f "$cache" ] && cache="/tmp/.f_results_${UID}"
        if [ -f "$cache" ]; then
            local target
            target=$(sed -n "${num}p" "$cache")
            if [ -n "$target" ]; then
                echo -n "$target" | wl-copy 2>/dev/null || true
                echo -e "\033[1;35m📋 [#${num}] Copied to clipboard! (Ready to paste with Ctrl+V)\033[0m"
                echo -e "   \033[1;32m$target\033[0m"
                return 0
            else
                echo -e "\033[1;31m❌ Item #${num} not found in search results.\033[0m"
                return 1
            fi
        fi
    fi

    if [ -x /usr/libexec/pk-command-not-found ]; then
        /usr/libexec/pk-command-not-found "$@"
        return $?
    fi

    echo "$cmd: command not found" >&2
    return 127
}


alias refresh='pkill -USR1 -f kitty'

# GUI 에디터(kwrite)로 파일 열기 (터미널 타일을 삼켜서 덮어씌움)
kw() {
    if [ -z "$1" ]; then
        nohup kwrite >/dev/null 2>&1 &
    else
        nohup kwrite "$@" >/dev/null 2>&1 &
    fi
}
alias edit='kw'
alias vim='micro'
alias vi='micro'
export EDITOR='micro'
export VISUAL='micro'
export TERMINAL='kitty'
. "$HOME/.cargo/env"
