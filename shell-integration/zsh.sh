#!/usr/bin/env zsh
# Futureminal Zsh Integration
# Source this file in ~/.zshrc:
#   source /path/to/futureminal/shell-integration/zsh.sh

# OSC 7 — Report working directory
futureminal_osc7() {
    local url="file://$HOST${PWD// /%20}"
    printf "\e]7;%s\e\\" "$url"
}

# OSC 133 — Command boundaries
futureminal_preexec() {
    printf "\e]133;B\e\\"
}

futureminal_precmd() {
    local exit_code=$?
    printf "\e]133;D;%d\e\\" "$exit_code"
    printf "\e]133;A\e\\"
    futureminal_osc7
}

# Register hooks
autoload -Uz add-zsh-hook
add-zsh-hook preexec futureminal_preexec
add-zsh-hook precmd futureminal_precmd

# Mark integration as loaded
export FUTUREMINAL_SHELL_INTEGRATION=1
