# learn_rust

Mina studier i Rust med boken *Learn Rust in a Month of Lunches*, med Claude som lärare.
Se [CLAUDE.md](CLAUDE.md) för upplägget och [framsteg.md](framsteg.md) för var jag är.

## Miljö

Allt installeras med [Devbox](https://www.jetify.com/devbox), så miljön blir likadan på alla maskiner:
Rust (version styrs av `rust-toolchain.toml`), zellij, helix, glow och bacon.

```sh
devbox shell        # gå in i miljön (första gången tar några minuter)
devbox run start    # öppna zellij med editor, tester och Claude
```

## Layouten (`layouts/rust.kdl`)

| Flik | Innehåll |
|------|----------|
| **Kod** | helix (vänster) · bacon kör testerna vid varje sparning (uppe höger) · terminal (nere höger) |
| **Claude** | Claude Code |

Byt flik med `Alt + ←/→`. Flytta mellan rutor med `Alt + piltangent`.

## Vanliga kommandon

```sh
cargo run --bin kap01                      # kör bokens exempel
cargo test --bin kap01_ovning              # kör övningarnas tester
glow ordlista.md                           # läs markdown snyggt i terminalen
```
