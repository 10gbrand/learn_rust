# learn_rust

Här lär jag mig Rust, steg för steg, med Claude som lärare. Övningarna har GIS-koppling.

| Resurs | Används till |
| --- | --- |
| [The Rust Programming Language](https://doc.rust-lang.org/book/) ("The Book") | Huvudboken. Läs ett kapitel i taget. |
| [Rustlings](https://github.com/rust-lang/rustlings) | Små övningar som följer bokens kapitel. |
| GIS-övningar i `src/bin/kapNN_ovning.rs` | Samma begrepp, men med koordinater, polygoner, projektioner osv. |
| *Learn Rust in a Month of Lunches* (Dave MacLeod) | En andra förklaring när The Book känns tung. |
| Claude | Förklarar, ger ledtrådar, granskar kod och quizzar. Se [CLAUDE.md](CLAUDE.md). |

**Var är jag nu?** Det står i [framsteg.md](framsteg.md).

---

## Kom igång på en ny maskin

1. Installera [Devbox](https://www.jetify.com/devbox), [VS Code](https://code.visualstudio.com/)
   och gärna [Task](https://taskfile.dev) (`brew install go-task`).
2. Öppna projektet inifrån Devbox-miljön, så att VS Code hittar rätt Rust:

   ```sh
   devbox shell   # första gången installeras Rust och Rustlings (några minuter)
   code .
   ```

3. Installera tilläggen som VS Code föreslår (rust-analyzer m.fl.).
4. Kontrollera att allt fungerar:

   ```sh
   task kör -- kap01   # ska skriva ut "Kapitel 1!"
   ```

Rust-versionen bestäms av [rust-toolchain.toml](rust-toolchain.toml), så alla maskiner
använder samma version.

---

## Så jobbar jag med ett kapitel

Varje kapitel går igenom samma steg. Bocka av i [framsteg.md](framsteg.md) efter hand.

### 1. Läs kapitlet

Läs kapitlet i [The Book](https://doc.rust-lang.org/book/) (`task bok` öppnar den).
Läs hellre långsamt och förstå än fort och glömma.

### 2. Skriv av exemplen

Skriv av bokens exempel i `src/bin/kapNN.rs` och kör dem:

```sh
task kör -- kap04
```

Skriv själv i stället för att klistra in. Ändra sedan i koden och se vad som händer.
Försök medvetet få kompilatorn att klaga. Det är så man lär sig.

> En ny fil i `src/bin/` blir automatiskt ett eget program. Skapa `src/bin/kap04.rs`
> med en `fn main() { }`, så går den att köra med `task kör -- kap04`.

### 3. Anteckna

Skriv egna anteckningar och frågor i `anteckningar/kapNN.md`:

- Vad var nytt?
- Vad var svårt?
- Hur skulle jag ha gjort det i Python?

Nya begrepp hamnar i [ordlista.md](ordlista.md) (engelska → svenska).

### 4. Gör Rustlings

I [framsteg.md](framsteg.md) står vilka Rustlings-övningar som hör till kapitlet.

```sh
task rustlings
```

Rustlings bevakar filerna och kör om när du sparar. Öppna övningen i VS Code
(`rustlings/exercises/...`) och gör den klar. I Rustlings-fönstret trycker du
`h` för en ledtråd, `n` för nästa övning och `l` för listan över alla övningar.

### 5. Gör GIS-övningen

Be Claude om en GIS-övning för kapitlet (om den inte redan finns). Den hamnar i
`src/bin/kapNN_ovning.rs` som funktioner med `todo!()` och färdiga tester.
I början är alla tester röda. Målet är att få dem gröna, ett i taget:

```sh
task testa -- kap03_ovning              # alla tester i övningen
task testa -- kap03_ovning ovning_1     # bara ett test
```

### 6. Låt Claude granska

När testerna är gröna: be Claude granska koden. Claude visar mer idiomatisk Rust
och uppdaterar [framsteg.md](framsteg.md). Kör gärna `task clippy` först. Clippy ger
egna förbättringstips.

### 7. Quiz

Be om ett quiz på kapitlet. Det du svarar fel på hamnar under "Öva mer på" i
[framsteg.md](framsteg.md), så att du kan repetera det senare.

---

## Att jobba med Claude

Claude är instruerad (i [CLAUDE.md](CLAUDE.md)) att svara på svenska, ge GIS-exempel,
jämföra med Python och **inte ge färdiga lösningar direkt**, utan ledtrådar först.

Exempel på vad du kan skriva:

| Situation | Skriv till exempel |
| --- | --- |
| Förstår inte ett begrepp | "Förklara lån (borrowing) med en GIS-liknelse." |
| Kompilatorfel | Klistra in felet: "Vad betyder det här felet?" |
| Fastnat på en övning | "Ge mig en ledtråd på ovning_3 i kap03_ovning." |
| Vill se lösningen | "Visa lösningen på rustlings variables3." |
| Klar med en övning | "Granska min kap03_ovning." |
| Ny övning | "Gör en GIS-övning för kapitel 4." |
| Repetition | "Quizza mig på kapitel 3." |
| Var var jag? | "Var är jag nu och vad ska jag göra härnäst?" |

### Läs kompilatorns felmeddelanden

Rusts kompilator är ovanligt hjälpsam. Läs hela felet nerifrån och upp:

- `error[E0382]`: felkoden. `rustc --explain E0382` ger en lång förklaring.
- `-->`: fil och rad där felet finns.
- `help:`: ofta ett konkret förslag på hur man rättar felet.

I VS Code visar rust-analyzer felen direkt med röda vågstreck, utan att du behöver köra något.

---

## Vanliga kommandon

`task` visar alla kommandon (se [Taskfile.yml](Taskfile.yml)). De körs via Devbox,
så de fungerar även utanför `devbox shell`.

| Kommando | Vad det gör |
| --- | --- |
| `task rustlings` | Starta Rustlings |
| `task kör -- kap01` | Kör ett program i `src/bin` (alias `task run`) |
| `task testa -- kap03_ovning` | Kör testerna för en övning (alias `task test`) |
| `task testa-allt` | Kör alla tester |
| `task kolla` | Kolla att koden kompilerar (snabbt) |
| `task clippy` | Tips om mer idiomatisk Rust |
| `task formatera` | Formatera koden med rustfmt |
| `task lista` | Lista programmen i `src/bin` |
| `task bok` | Öppna The Rust Book |

Utan Task (inne i `devbox shell`):

```sh
cargo run --bin kap01
cargo test --bin kap03_ovning
cd rustlings && rustlings
```

---

## Projektstruktur

```text
learn_rust/
├── README.md              ← den här filen
├── CLAUDE.md              ← instruktioner till Claude (lärarrollen)
├── framsteg.md            ← var jag är och vad jag ska öva mer på. Börja här!
├── ordlista.md            ← begrepp engelska → svenska
├── anteckningar/
│   └── kapNN.md           ← mina anteckningar och frågor per kapitel
├── src/bin/
│   ├── kapNN.rs           ← bokens exempel som jag skriver av och testar
│   └── kapNN_ovning.rs    ← GIS-övningar med todo!() och tester
├── rustlings/             ← Rustlings (eget Cargo-projekt)
├── Taskfile.yml           ← kortkommandon (task ...)
├── devbox.json            ← installerar Rust och Rustlings
└── rust-toolchain.toml    ← vilken Rust-version som används
```

---

## Tips

- **Lite varje dag** slår mycket en gång i veckan. Även 20 minuter räcker.
- **Kapitel 4 (ownership)** är det stora steget i Rust. Ta god tid på dig där.
  Resten av boken bygger på det.

- **Kämpa lite först** innan du ber om en ledtråd. Det är när det tar emot som man lär sig.
- **Committa ofta**, t.ex. efter varje klar övning. Då syns framstegen i git-historiken.
