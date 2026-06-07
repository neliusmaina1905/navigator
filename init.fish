if command -sq navigator
    navigator init fish | source
else
    echo 'navigator: command not found, please install it from https://github.com/kchepsoo/navigator'
end
