// Kapitel 3 (Common Programming Concepts) – GIS-övningar
// Gör gärna Rustlings-övningarna variables, functions och if först.
//
// Byt ut varje `todo!()` mot riktig kod. Kör testerna med:
//     cargo test --bin kap03_ovning
//
// I början är alla tester röda (de "panikar" på todo!()).
// Målet är att få alla gröna. Gör en i taget!
//
// Tips: kör bara ett test åt gången med
//     cargo test --bin kap03_ovning ovning_1

#![allow(unused)] // stänger av varningar om oanvända variabler medan du jobbar

// ---------------------------------------------------------------------------
// Övning 1: Typer
// En punkt har en x-koordinat (easting) i SWEREF 99 TM, i meter.
// Returnera värdet 674032.357 med rätt typ.
// Fundera: varför är returtypen f64 och inte f32 eller i32?
// ---------------------------------------------------------------------------
fn sweref_easting() -> f64 {
    todo!()
}

// ---------------------------------------------------------------------------
// Övning 2: Grader till radianer
// Många formler (t.ex. avstånd på jordklotet) räknar i radianer.
// radianer = grader * π / 180
// Ledtråd: π finns som std::f64::consts::PI
// ---------------------------------------------------------------------------
fn till_radianer(grader: f64) -> f64 {
    todo!()
}

// ---------------------------------------------------------------------------
// Övning 3: Typomvandling (casting)
// Du har räknat antal punkter i ett lager (u32) och total längd (f64).
// Returnera genomsnittlig längd per punkt.
// Ledtråd: du kan inte dela f64 med u32 direkt. Titta på nyckelordet `as`.
// ---------------------------------------------------------------------------
fn medellangd(total_langd: f64, antal: u32) -> f64 {
    todo!()
}

// ---------------------------------------------------------------------------
// Övning 4: Föränderliga variabler (mut)
// Räkna ut summan av alla tal från 1 till och med `antal_zoomnivaer`.
// (Använd en loop: `for i in 1..=antal_zoomnivaer { ... }`)
// Ledtråd: variabeln som håller summan måste vara `mut`.
// ---------------------------------------------------------------------------
fn summa_zoomnivaer(antal_zoomnivaer: u32) -> u32 {
    todo!()
}

// ---------------------------------------------------------------------------
// Övning 5: Skuggning (shadowing)
// Du får en höjd i fot. Använd skuggning: skapa en ny variabel med SAMMA
// namn (`hojd`) som innehåller höjden i meter (1 fot = 0.3048 m),
// och avrunda sedan till närmaste heltal och returnera som i32.
// Ledtråd: .round() avrundar en f64.
// ---------------------------------------------------------------------------
fn fot_till_meter(hojd: f64) -> i32 {
    todo!()
}

// ---------------------------------------------------------------------------
// Övning 6: Formaterad utskrift
// Returnera en text som ser ut så här (3 decimaler):
//     "POINT (18.071 59.325)"
// Detta är WKT-format (Well-Known Text) som du säkert känner igen från GIS!
// Ledtråd: format!() fungerar som println!() men returnerar en String.
//          {:.3} ger 3 decimaler.
// ---------------------------------------------------------------------------
fn punkt_som_wkt(lon: f64, lat: f64) -> String {
    todo!()
}

fn main() {
    println!("Kör testerna med: cargo test --bin kap03_ovning");
}

// ---------------------------------------------------------------------------
// Tester – ändra inte här nedanför (men läs gärna!)
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ovning_1_typer() {
        assert_eq!(sweref_easting(), 674032.357);
    }

    #[test]
    fn ovning_2_radianer() {
        assert!((till_radianer(180.0) - std::f64::consts::PI).abs() < 1e-10);
        assert!((till_radianer(90.0) - std::f64::consts::FRAC_PI_2).abs() < 1e-10);
        assert_eq!(till_radianer(0.0), 0.0);
    }

    #[test]
    fn ovning_3_casting() {
        assert_eq!(medellangd(100.0, 4), 25.0);
        assert_eq!(medellangd(7.5, 3), 2.5);
    }

    #[test]
    fn ovning_4_mut() {
        assert_eq!(summa_zoomnivaer(1), 1);
        assert_eq!(summa_zoomnivaer(4), 10);
        assert_eq!(summa_zoomnivaer(18), 171);
    }

    #[test]
    fn ovning_5_skuggning() {
        assert_eq!(fot_till_meter(1000.0), 305);
        assert_eq!(fot_till_meter(29032.0), 8849); // Mount Everest
    }

    #[test]
    fn ovning_6_wkt() {
        assert_eq!(punkt_som_wkt(18.0686, 59.3293), "POINT (18.069 59.329)");
        assert_eq!(punkt_som_wkt(11.97, 57.7), "POINT (11.970 57.700)");
    }
}
