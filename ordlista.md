# Ordlista – engelska → svenska

| Engelska | Svenska | Förklaring |
|----------|---------|------------|
| variable | variabel | Ett namn som pekar på ett värde: `let x = 5;` |
| mutable / `mut` | föränderlig | Variabler kan som standard **inte** ändras. Skriv `let mut x` om de ska kunna det. |
| immutable | oföränderlig | Standardläget i Rust. Motsatsen till Python, där allt kan ändras. |
| type | typ | Vilken sorts värde något är, t.ex. `i32` (heltal) eller `f64` (decimaltal). |
| type inference | typhärledning | Kompilatorn räknar ut typen själv: `let x = 5.0;` blir `f64`. |
| integer (`i32`, `u32` …) | heltal | `i` = kan vara negativt, `u` (unsigned) = bara 0 och uppåt. Siffran är antal bitar. |
| float (`f32`, `f64`) | flyttal / decimaltal | Använd `f64` för koordinater, eftersom `f32` ger för dålig precision. |
| casting (`as`) | typomvandling | `x as f64` gör om ett värde till en annan typ. |
| shadowing | skuggning | Att skapa en ny variabel med samma namn: `let x = x * 2;` |
| macro (`println!`) | makro | Ser ut som en funktion men slutar med `!`. Skriver kod åt dig när programmet kompileras. |
| Display `{}` / Debug `{:?}` | visning / felsökningsutskrift | `{}` är snygg utskrift för användare, `{:?}` är utskrift för programmerare. |
| compiler | kompilator | Programmet (`rustc`) som översätter din kod till ett körbart program och hittar fel innan programmet körs. |
| expression | uttryck | Kod som ger ett värde, t.ex. `x * 2` eller `println!(...)`. Sista uttrycket i en funktion (utan `;`) blir funktionens returvärde. |
| statement | sats | Kod som gör något men inte ger något värde, t.ex. `let x = 5;`. Ett `;` gör om ett uttryck till en sats. |
| unit `()` | unit / "ingenting" | Typen och värdet som betyder "inget värde". Funktioner utan `->` (som `main`) returnerar `()`. Ungefär som `None` i Python. |
| edition | utgåva | En "språkversion" av Rust som anges i `Cargo.toml`. Kommer bara vart tredje år ungefär (2015, 2018, 2021, 2024) och är skild från kompilatorns versionsnummer (t.ex. 1.99). |
| function | funktion | En namngiven bit kod som tar in värden (parametrar) och kan lämna tillbaka ett värde: `fn avstand(a: f64, b: f64) -> f64`. |
| interface | gränssnitt | "Kontaktytan" utåt: det man ser och använder utifrån (namn, parametrar, returtyp), men inte hur det fungerar inuti. |
| API (Application Programming Interface) | programmeringsgränssnitt | De funktioner och typer som ett program eller bibliotek **väljer att visa** för andra program. Kan vara ett bibliotek (t.ex. `shapely` i Python) eller en webbtjänst (t.ex. WFS). |
| signature | signatur | Funktionens "första rad": namn, parametrar och returtyp. Det är funktionens gränssnitt. |
| `pub` (public) | publik / offentlig | Gör en funktion synlig utanför sin modul. Utan `pub` är den privat. Det som är `pub` är bibliotekets API. (Kapitel 7.) |
| trait | trait (egenskap) | Rusts sätt att beskriva ett gränssnitt som flera typer kan uppfylla. Liknar "interface" i andra språk. (Kapitel 10.) |
| scalar type | skalär typ | En typ som rymmer **ett enda** värde. Rust har fyra: heltal, flyttal, `bool` och `char`. Motsats: sammansatta typer (compound types) som tupler och arrayer. |
| `bool` | boolesk typ / sanningsvärde | `true` eller `false`. Som `True`/`False` i Python. |
| `char` | tecken | Ett enda Unicode-tecken med enkla citattecken: `'N'`, `'å'`. (Text med dubbla citattecken är en sträng.) |
| `isize` / `usize` (pointer size) | heltal i pekarstorlek | Heltal vars storlek beror på datorn: 64 bitar på en 64-bitarsdator. `usize` används för index och längder, t.ex. `punkter[i]` och `punkter.len()`. |
| pointer | pekare | En minnesadress, "var i minnet något ligger". Som ett fastighetsnummer som pekar ut en fastighet. |
