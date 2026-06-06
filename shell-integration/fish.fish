#!/usr/bin/env fish
# Futureminal Fish Integration
# Source this file in ~/.config/fish/config.fish:
#   source /path/to/futureminal/shell-integration/fish.fish

function __futureminal_osc7 --on-variable PWD
    set -l url "file://$hostname"(pwd | string replace -a ' ' '%20')
    printf "\e]7;%s\e\\" "$url"
end

function __futureminal_preexec --on-event fish_preexec
    printf "\e]133;B\e\\"
end

function __futureminal_precmd --on-event fish_prompt
    set -l exit_code $status
    printf "\e]133;D;%d\e\\" "$exit_code"
    printf "\e]133;A\e\\"
end

set -gx FUTUREMINAL_SHELL_INTEGRATION 1
