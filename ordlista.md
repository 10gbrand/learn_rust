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
