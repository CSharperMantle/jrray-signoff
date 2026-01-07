# signoff

Add signoff line to jj description

## usage

Install `signoff` binary into path, e.g., `cargo install --path .`.

Modify `signoff.{sh,bat}` to taste. It currently uses whatever name and email is
configured for the jj project being used.

Add a `jj signoff` alias:

```toml
[aliases]
signoff = [
  "--config",
  "ui.editor=<path/to/signoff.{sh,bat}>",
  "describe",
]
```

Use `jj signoff` to add the signoff line to the current commit.
