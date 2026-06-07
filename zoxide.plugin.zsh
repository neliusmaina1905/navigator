if (( $+commands[navigator] )); then
  eval "$(navigator init zsh)"
else
  echo 'navigator: command not found, please install it from https://github.com/kchepsoo/navigator'
fi
