#!/usr/bin/env bash
# Futureminal Bash Integration
# Source this file in ~/.bashrc:
#   source /path/to/futureminal/shell-integration/bash.sh

# OSC 7 — Report working directory
__futureminal_osc7() {
    local url="file://$HOSTNAME$PWD"
    printf "\e]7;%s\e\\" "$url"
}

# OSC 133 — Command boundaries
__futureminal_preexec() {
    printf "\e]133;B\e\\"
}

__futureminal_precmd() {
    local exit_code=$?
    printf "\e]133;D;%d\e\\" "$exit_code"
    printf "\e]133;A\e\\"
    __futureminal_osc7
}

# Install hooks if available
if [[ -n "${bash_preexec_imported:-}" || -f "${XDG_CONFIG_HOME:-$HOME/.config}/bash-preexec/bash-preexec.sh" ]]; then
    source "${XDG_CONFIG_HOME:-$HOME/.config}/bash-preexec/bash-preexec.sh" 2>/dev/null
    preexec_functions+=(__futureminal_preexec)
    precmd_functions+=(__futureminal_precmd)
else
    # Fallback: basic PROMPT_COMMAND integration
    PROMPT_COMMAND='__futureminal_precmd'
    trap '__futureminal_preexec' DEBUG
fi

# Mark integration as loaded
export FUTUREMINAL_SHELL_INTEGRATION=1
