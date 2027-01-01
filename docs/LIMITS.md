# Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again as soon as it changes, an address every five minutes.

Where you pay by use there is no share, only what is left. Give that instead, or next to the windows:

```json
[
  { "name": "API", "balance": 12.40, "currency": "USD" },
  { "name": "Work", "maker": "Claude", "windows": [{ "label": "Spending", "used": 250, "of": 1000, "currency": "USD" }] }
]
```

`currency` is a code of three letters, or a word such as `credits`. `maker` names the service an account belongs to, so that accounts of one
service stand together. What [DeepSeek](https://api-docs.deepseek.com/api/get-user-balance/) and
[OpenRouter](https://openrouter.ai/docs/api/api-reference/credits/get-remaining-credits) answer to a question for the balance is understood as
it is: a script that asks them every now and then and saves the answer is enough. The key stays with that script; Huedock has no place for one,
and it does not belong into an address either. What `agy usage --json` of Antigravity prints is understood in the same way. Huedock does not start
that one, because Google does not want other programs to.

## Several accounts of Claude Code

If you keep them apart with `CLAUDE_CONFIG_DIR`, each account shows up on its own, named after its folder: `.claude-work` is *Claude work*.
Huedock connects one folder by itself. For the others, copy the `statusLine` part of that `settings.json` into theirs. Claude Code inside
WSL can use the same command, with the path of Linux and `WSLENV=CLAUDE_CONFIG_DIR` in front of it.
