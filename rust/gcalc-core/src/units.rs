use crate::currency::{CurrencyManager, CURRENCIES};
use crate::number::Number;

macro_rules! unit {
    ($name:expr, $display:expr, $from:expr, $to:expr, [$($symbol:expr),* $(,)?]) => {
        Unit {
            name: $name,
            display_name: $display,
            symbols: vec![$($symbol),*],
            from: $from,
            to: $to,
        }
    };
}

pub struct Unit {
    pub name: &'static str,
    pub display_name: &'static str,
    pub symbols: Vec<&'static str>,
    pub from: Option<&'static str>,
    pub to: Option<&'static str>,
}

impl Unit {
    pub fn matches_symbol(&self, symbol: &str, case_sensitive: bool) -> bool {
        self.symbols.iter().any(|candidate| {
            if case_sensitive {
                *candidate == symbol
            } else {
                candidate.to_lowercase() == symbol.to_lowercase()
            }
        })
    }

    fn convert_from(&self, value: &Number, currencies: &CurrencyManager) -> Option<Number> {
        if let Some(expression) = self.from {
            return evaluate(expression, value);
        }
        let rate = currencies.get_value(self.name)?;
        value.div(&rate).ok()
    }

    fn convert_to(&self, value: &Number, currencies: &CurrencyManager) -> Option<Number> {
        if let Some(expression) = self.to {
            return evaluate(expression, value);
        }
        let rate = currencies.get_value(self.name)?;
        Some(value.mul(&rate))
    }
}

pub struct UnitCategory {
    pub name: &'static str,
    pub display_name: &'static str,
    pub units: Vec<Unit>,
}

impl UnitCategory {
    pub fn get_unit_by_symbol(&self, symbol: &str) -> Option<&Unit> {
        let exact: Vec<&Unit> = self
            .units
            .iter()
            .filter(|unit| unit.matches_symbol(symbol, true))
            .collect();
        match exact.len() {
            1 => return Some(exact[0]),
            0 => {}
            _ => return None,
        }
        let folded: Vec<&Unit> = self
            .units
            .iter()
            .filter(|unit| unit.matches_symbol(symbol, false))
            .collect();
        if folded.len() == 1 {
            Some(folded[0])
        } else {
            None
        }
    }

    pub fn convert(
        &self,
        value: &Number,
        from: &Unit,
        to: &Unit,
        currencies: &CurrencyManager,
    ) -> Option<Number> {
        let intermediate = from.convert_from(value, currencies)?;
        to.convert_to(&intermediate, currencies)
    }
}

/// Port of `UnitManager` (`lib/unit.vala`).
pub struct UnitManager {
    pub categories: Vec<UnitCategory>,
}

impl Default for UnitManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitManager {
    pub fn new() -> Self {
        let mut manager = UnitManager {
            categories: Vec::new(),
        };

        let mut angle = category("angle", "Angle");
        angle.units.push(unit!(
            "degree",
            "Degrees (Decimal)",
            Some("π*x/180"),
            Some("180x/π"),
            ["degree", "degrees", "deg"]
        ));
        angle
            .units
            .push(unit!("dms", "Degrees (D°M′S″)", None, None, []));
        angle.units.push(unit!(
            "radian",
            "Radians",
            Some("x"),
            Some("x"),
            ["radian", "radians", "rad"]
        ));
        angle.units.push(unit!(
            "gradian",
            "Gradians",
            Some("π*x/200"),
            Some("200x/π"),
            ["gradian", "gradians", "grad"]
        ));
        manager.categories.push(angle);

        let mut length = category("length", "Length");
        length.units.push(unit!(
            "parsec",
            "Parsecs",
            Some("30857000000000000x"),
            Some("x/30857000000000000"),
            ["parsec", "parsecs", "pc"]
        ));
        length.units.push(unit!(
            "lightyear",
            "Light Years",
            Some("9460730472580800x"),
            Some("x/9460730472580800"),
            ["lightyear", "lightyears", "ly"]
        ));
        length.units.push(unit!(
            "astronomical-unit",
            "Astronomical Units",
            Some("149597870700x"),
            Some("x/149597870700"),
            ["au"]
        ));
        length.units.push(unit!(
            "rack-unit",
            "Rack Units",
            Some("x/22.49718785151856"),
            Some("22.49718785151856x"),
            ["U"]
        ));
        length.units.push(unit!(
            "nautical-mile",
            "Nautical Miles",
            Some("1852x"),
            Some("x/1852"),
            ["nmi"]
        ));
        length.units.push(unit!(
            "mile",
            "Miles",
            Some("1609.344x"),
            Some("x/1609.344"),
            ["mile", "miles", "mi"]
        ));
        length.units.push(unit!(
            "kilometer",
            "Kilometers",
            Some("1000x"),
            Some("x/1000"),
            ["kilometer", "kilometers", "km", "kms"]
        ));
        length.units.push(unit!(
            "cable",
            "Cables",
            Some("219.456x"),
            Some("x/219.456"),
            ["cable", "cables", "cb"]
        ));
        length.units.push(unit!(
            "fathom",
            "Fathoms",
            Some("1.8288x"),
            Some("x/1.8288"),
            ["fathom", "fathoms", "ftm"]
        ));
        length.units.push(unit!(
            "meter",
            "Meters",
            Some("x"),
            Some("x"),
            ["meter", "meters", "m"]
        ));
        length.units.push(unit!(
            "yard",
            "Yards",
            Some("0.9144x"),
            Some("x/0.9144"),
            ["yard", "yards", "yd"]
        ));
        length.units.push(unit!(
            "foot",
            "Feet",
            Some("0.3048x"),
            Some("x/0.3048"),
            ["foot", "feet", "ft"]
        ));
        length.units.push(unit!(
            "inch",
            "Inches",
            Some("0.0254x"),
            Some("x/0.0254"),
            ["inch", "inches", "in"]
        ));
        length.units.push(unit!(
            "centimeter",
            "Centimeters",
            Some("x/100"),
            Some("100x"),
            ["centimeter", "centimeters", "cm", "cms"]
        ));
        length.units.push(unit!(
            "millimeter",
            "Millimeters",
            Some("x/1000"),
            Some("1000x"),
            ["millimeter", "millimeters", "mm"]
        ));
        length.units.push(unit!(
            "micrometer",
            "Micrometers",
            Some("x/1000000"),
            Some("1000000x"),
            ["micrometer", "micrometers", "um"]
        ));
        length.units.push(unit!(
            "nanometer",
            "Nanometers",
            Some("x/1000000000"),
            Some("1000000000x"),
            ["nanometer", "nanometers", "nm"]
        ));
        length.units.push(unit!(
            "point",
            "Desktop Publishing Points",
            Some("0.000352777778x"),
            Some("x/0.000352777778"),
            ["point", "pt", "points", "pts"]
        ));
        manager.categories.push(length);

        let mut area = category("area", "Area");
        area.units.push(unit!(
            "hectare",
            "Hectares",
            Some("10000x"),
            Some("x/10000"),
            ["hectare", "hectares", "ha"]
        ));
        area.units.push(unit!(
            "acre",
            "Acres",
            Some("4046.8564224x"),
            Some("x/4046.8564224"),
            ["acre", "acres"]
        ));
        area.units.push(unit!(
            "square-mile",
            "Square Miles",
            Some("2589988.110336x"),
            Some("x/2589988.110336"),
            ["mi²"]
        ));
        area.units.push(unit!(
            "square-foot",
            "Square Feet",
            Some("x/10.763910417"),
            Some("10.763910417x"),
            ["ft²"]
        ));
        area.units.push(unit!(
            "square-kilometer",
            "Square Kilometers",
            Some("1000000x"),
            Some("0.000001x"),
            ["km²"]
        ));
        area.units.push(unit!(
            "square-meter",
            "Square Meters",
            Some("x"),
            Some("x"),
            ["m²"]
        ));
        area.units.push(unit!(
            "square-centimeter",
            "Square Centimeters",
            Some("0.0001x"),
            Some("10000x"),
            ["cm²"]
        ));
        area.units.push(unit!(
            "square-millimeter",
            "Square Millimeters",
            Some("0.000001x"),
            Some("1000000x"),
            ["mm²"]
        ));
        manager.categories.push(area);

        let mut volume = category("volume", "Volume");
        volume.units.push(unit!(
            "cubic-meter",
            "Cubic Meters",
            Some("1000x"),
            Some("x/1000"),
            ["m³"]
        ));
        volume.units.push(unit!(
            "imperial-gallon",
            "British Gallons",
            Some("4.54609x"),
            Some("x/4.54609"),
            ["imp_gallon", "imp_gallons", "imp_gal"]
        ));
        volume.units.push(unit!(
            "gallon",
            "US Gallons",
            Some("3.785412x"),
            Some("x/3.785412"),
            ["gallon", "gallons", "gal"]
        ));
        volume.units.push(unit!(
            "litre",
            "Liters",
            Some("x"),
            Some("x"),
            ["litre", "litres", "liter", "liters", "L"]
        ));
        volume.units.push(unit!(
            "quart",
            "US Quarts",
            Some("0.9463529x"),
            Some("x/0.9463529"),
            ["quart", "quarts", "qt"]
        ));
        volume.units.push(unit!(
            "imperial-pint",
            "British Pints",
            Some("0.56826125x"),
            Some("x/0.56826125"),
            ["imp_pint", "imp_pints", "imp_pt"]
        ));
        volume.units.push(unit!(
            "pint",
            "US Pints",
            Some("0.4731765x"),
            Some("x/0.4731765"),
            ["pint", "pints", "pt"]
        ));
        volume.units.push(unit!(
            "cup",
            "Metric Cups",
            Some("0.25x"),
            Some("4x"),
            ["cup", "cups", "cp"]
        ));
        volume.units.push(unit!(
            "millilitre",
            "Milliliters",
            Some("0.001x"),
            Some("1000x"),
            [
                "millilitre",
                "millilitres",
                "milliliter",
                "milliliters",
                "mL",
                "cm³"
            ]
        ));
        volume.units.push(unit!(
            "microlitre",
            "Microliters",
            Some("0.000001x"),
            Some("1000000x"),
            ["mm³", "μL", "uL"]
        ));
        manager.categories.push(volume);

        let mut weight = category("weight", "Mass");
        weight.units.push(unit!(
            "tonne",
            "Tonnes",
            Some("1000x"),
            Some("x/1000"),
            ["tonne", "tonnes"]
        ));
        weight.units.push(unit!(
            "kilograms",
            "Kilograms",
            Some("x"),
            Some("x"),
            [
                "kilogram",
                "kilograms",
                "kilogramme",
                "kilogrammes",
                "kg",
                "kgs"
            ]
        ));
        weight.units.push(unit!(
            "pound",
            "Pounds",
            Some("0.45359237x"),
            Some("x/0.45359237"),
            ["pound", "pounds", "lb", "lbs"]
        ));
        weight.units.push(unit!(
            "ounce",
            "Ounces",
            Some("0.02834952x"),
            Some("x/0.02834952"),
            ["ounce", "ounces", "oz"]
        ));
        weight.units.push(unit!(
            "troy-ounce",
            "Troy Ounces",
            Some("0.0311034768x"),
            Some("x/0.0311034768"),
            ["Troy ounce", "Troy ounces", "ozt"]
        ));
        weight.units.push(unit!(
            "gram",
            "Grams",
            Some("0.001x"),
            Some("1000x"),
            ["gram", "grams", "gramme", "grammes", "g"]
        ));
        weight.units.push(unit!(
            "milligram",
            "Milligrams",
            Some("0.000001x"),
            Some("1000000x"),
            [
                "milligram",
                "milligrams",
                "milligramme",
                "milligrammes",
                "mg"
            ]
        ));
        weight.units.push(unit!(
            "microgram",
            "Micrograms",
            Some("0.000000001x"),
            Some("1000000000x"),
            [
                "microgram",
                "micrograms",
                "microgramme",
                "microgrammes",
                "μg",
                "ug"
            ]
        ));
        weight.units.push(unit!(
            "stone",
            "Stone",
            Some("6.350293x"),
            Some("x/6.350293"),
            ["stone", "st", "stones"]
        ));
        manager.categories.push(weight);

        let mut speed = category("speed", "Speed");
        speed.units.push(unit!(
            "kilometers-hour",
            "Kilometers per Hour",
            Some("x/3.6"),
            Some("3.6x"),
            ["kilometers per hour", "kmph", "kmh", "kph"]
        ));
        speed.units.push(unit!(
            "miles-hour",
            "Miles per Hour",
            Some("x/2.23693629"),
            Some("2.23693629x"),
            ["milesph", "miles per hour", "mi/h", "miph", "mph"]
        ));
        speed.units.push(unit!(
            "meters-second",
            "Meters per Second",
            Some("x"),
            Some("x"),
            ["meters per second", "mps"]
        ));
        speed.units.push(unit!(
            "feet-second",
            "Feet per Second",
            Some("x/3.28084"),
            Some("3.28084x"),
            ["fps", "feet per second", "feetps"]
        ));
        speed.units.push(unit!(
            "knot",
            "Knots",
            Some("x/1.94384449"),
            Some("1.94384449x"),
            ["kt", "kn", "nd", "knot", "knots"]
        ));
        manager.categories.push(speed);

        let mut duration = category("duration", "Duration");
        duration.units.push(unit!(
            "century",
            "Centuries",
            Some("3155760000x"),
            Some("x/3155760000"),
            ["century", "centuries"]
        ));
        duration.units.push(unit!(
            "decade",
            "Decades",
            Some("315576000x"),
            Some("x/315576000"),
            ["decade", "decades"]
        ));
        duration.units.push(unit!(
            "year",
            "Years",
            Some("31557600x"),
            Some("x/31557600"),
            ["year", "years"]
        ));
        duration.units.push(unit!(
            "month",
            "Months",
            Some("2629800x"),
            Some("x/2629800"),
            ["month", "months"]
        ));
        duration.units.push(unit!(
            "week",
            "Weeks",
            Some("604800x"),
            Some("x/604800"),
            ["week", "weeks"]
        ));
        duration.units.push(unit!(
            "day",
            "Days",
            Some("86400x"),
            Some("x/86400"),
            ["day", "days"]
        ));
        duration.units.push(unit!(
            "hour",
            "Hours",
            Some("3600x"),
            Some("x/3600"),
            ["hour", "hours"]
        ));
        duration.units.push(unit!(
            "minute",
            "Minutes",
            Some("60x"),
            Some("x/60"),
            ["minute", "minutes"]
        ));
        duration.units.push(unit!(
            "second",
            "Seconds",
            Some("x"),
            Some("x"),
            ["second", "seconds", "s"]
        ));
        duration.units.push(unit!(
            "millisecond",
            "Milliseconds",
            Some("0.001x"),
            Some("1000x"),
            ["millisecond", "milliseconds", "ms"]
        ));
        duration.units.push(unit!(
            "microsecond",
            "Microseconds",
            Some("0.000001x"),
            Some("1000000x"),
            ["microsecond", "microseconds", "us", "μs"]
        ));
        duration.units.push(unit!(
            "nanosecond",
            "Nanoseconds",
            Some("0.000000001x"),
            Some("1000000000x"),
            ["nanosecond", "nanoseconds", "ns"]
        ));
        manager.categories.push(duration);

        let mut frequency = category("frequency", "Frequency");
        frequency.units.push(unit!(
            "hertz",
            "Hertz",
            Some("x"),
            Some("x"),
            ["hertz", "Hz"]
        ));
        frequency.units.push(unit!(
            "kilohertz",
            "Kilohertz",
            Some("1000x"),
            Some("x/1000"),
            ["kilohertz", "kHz"]
        ));
        frequency.units.push(unit!(
            "megahertz",
            "Megahertz",
            Some("1000000x"),
            Some("x/1000000"),
            ["megahertz", "MHz"]
        ));
        frequency.units.push(unit!(
            "gigahertz",
            "Gigahertz",
            Some("1000000000x"),
            Some("x/1000000000"),
            ["gigahertz", "GHz"]
        ));
        frequency.units.push(unit!(
            "terahertz",
            "Terahertz",
            Some("1000000000000x"),
            Some("x/1000000000000"),
            ["terahertz", "THz"]
        ));
        manager.categories.push(frequency);

        let mut temperature = category("temperature", "Temperature");
        temperature.units.push(unit!(
            "degree-celsius",
            "Celsius",
            Some("x+273.15"),
            Some("x-273.15"),
            ["degC", "°C", "˚C", "C", "c", "Celsius", "celsius"]
        ));
        temperature.units.push(unit!(
            "degree-fahrenheit",
            "Fahrenheit",
            Some("(x+459.67)*5/9"),
            Some("x*9/5-459.67"),
            ["degF", "°F", "˚F", "F", "f", "Fahrenheit", "fahrenheit"]
        ));
        temperature.units.push(unit!(
            "degree-kelvin",
            "Kelvin",
            Some("x"),
            Some("x"),
            ["k", "K", "Kelvin", "kelvin"]
        ));
        temperature.units.push(unit!(
            "degree-rankine",
            "Rankine",
            Some("x*5/9"),
            Some("x*9/5"),
            ["degR", "°R", "˚R", "°Ra", "˚Ra", "r", "R", "Rankine", "rankine"]
        ));
        manager.categories.push(temperature);

        let mut energy = category("energy", "Energy");
        energy.units.push(unit!(
            "joule",
            "Joules",
            Some("x"),
            Some("x"),
            ["Joule", "J", "joule", "joules"]
        ));
        energy.units.push(unit!(
            "kilojoule",
            "Kilojoules",
            Some("1000x"),
            Some("x/1000"),
            ["KJ", "kilojoules", "kilojoule"]
        ));
        energy.units.push(unit!(
            "megajoule",
            "Megajoules",
            Some("1000000x"),
            Some("x/1000000"),
            ["MJ", "megajoules", "megajoule"]
        ));
        energy.units.push(unit!(
            "kilowatthour",
            "Kilowatt-Hours",
            Some("3600000x"),
            Some("x/3600000"),
            ["kwh", "kWh", "kilowatt-hour", "kilowatthour"]
        ));
        energy.units.push(unit!(
            "btu",
            "British Thermal Units",
            Some("x*1054.350264489"),
            Some("x/1054.350264489"),
            ["btu", "BTU"]
        ));
        energy.units.push(unit!(
            "calorie",
            "Calories",
            Some("x*4.184"),
            Some("x/4.184"),
            ["calories", "calorie", "cal"]
        ));
        energy.units.push(unit!(
            "kilocalorie",
            "Kilocalories",
            Some("x*4184"),
            Some("x/4184"),
            ["kilocalories", "kilocalorie", "kcal"]
        ));
        energy.units.push(unit!(
            "erg",
            "Ergs",
            Some("x/10000000"),
            Some("x*10000000"),
            ["ergs", "erg"]
        ));
        energy.units.push(unit!(
            "ev",
            "Electron Volts",
            Some("x*1.602176634/10000000000000000000"),
            Some("x/1.602176634*10000000000000000000"),
            ["electronvolt", "electronvolts", "ev"]
        ));
        energy.units.push(unit!(
            "ftlb",
            "Foot-Pounds",
            Some("x*1.3558179483314004"),
            Some("x/1.3558179483314004"),
            ["foot-pound", "foot-pounds", "ft-lb", "ft-lbs"]
        ));
        manager.categories.push(energy);

        let mut pressure = category("pressure", "Pressure");
        pressure.units.push(unit!(
            "pascal",
            "Pascals",
            Some("x"),
            Some("x"),
            ["Pascal", "pascal", "Pa"]
        ));
        pressure.units.push(unit!(
            "kilopascal",
            "Kilopascals",
            Some("1000x"),
            Some("x/1000"),
            ["Kilopascal", "kilopascal", "kPa"]
        ));
        pressure.units.push(unit!(
            "hectopascal",
            "Hectopascals",
            Some("100x"),
            Some("x/100"),
            ["Hectopascal", "hectopascal", "hPa"]
        ));
        pressure.units.push(unit!(
            "bar",
            "Bars",
            Some("100000x"),
            Some("x/100000"),
            ["Bar", "bar"]
        ));
        pressure.units.push(unit!(
            "atm",
            "Standard Atmospheres",
            Some("101325x"),
            Some("x/101325"),
            [
                "Standard Atmosphere",
                "Standard atmosphere",
                "standard atmosphere",
                "Atm",
                "atm"
            ]
        ));
        pressure.units.push(unit!(
            "mmhg",
            "Millimeters of Mercury",
            Some("133.322387415x"),
            Some("x/133.322387415"),
            ["Millimeter of Mercury", "millimeter of mercury", "mmHg"]
        ));
        pressure.units.push(unit!(
            "inhg",
            "Inches of Mercury",
            Some("3386.38x"),
            Some("x/3386.38"),
            ["Inch of Mercury", "inch of mercury", "inHg"]
        ));
        pressure.units.push(unit!(
            "psi",
            "Pounds per Square Inch",
            Some("6894.759x"),
            Some("x/6894.759"),
            ["Pound per Square Inch", "pound per square inch", "psi"]
        ));
        manager.categories.push(pressure);

        let mut storage = category("digitalstorage", "Digital Storage");
        storage.units.push(unit!(
            "bit",
            "Bits",
            Some("x/8"),
            Some("8x"),
            ["bit", "bits", "b"]
        ));
        storage.units.push(unit!(
            "byte",
            "Bytes",
            Some("x"),
            Some("x"),
            ["byte", "bytes", "B"]
        ));
        storage.units.push(unit!(
            "nibble",
            "Nibbles",
            Some("x/2"),
            Some("2x"),
            ["nibble", "nibbles"]
        ));
        for &(name, display, factor, inverse, symbols) in DIGITAL_STORAGE {
            storage.units.push(Unit {
                name,
                display_name: display,
                symbols: symbols.to_vec(),
                from: Some(factor),
                to: Some(inverse),
            });
        }
        manager.categories.push(storage);

        let mut currency = category("currency", "Currency");
        for &(code, display, _symbol) in CURRENCIES {
            currency.units.push(Unit {
                name: code,
                display_name: display,
                symbols: vec![code],
                from: None,
                to: None,
            });
        }
        manager.categories.push(currency);

        let mut base = category("numberbase", "Number Base");
        base.units
            .push(unit!("2", "Binary", Some("x"), Some("x"), ["2"]));
        base.units
            .push(unit!("8", "Octal", Some("x"), Some("x"), ["8"]));
        base.units
            .push(unit!("10", "Decimal", Some("x"), Some("x"), ["10"]));
        base.units
            .push(unit!("16", "Hexadecimal", Some("x"), Some("x"), ["16"]));
        manager.categories.push(base);

        manager
    }

    pub fn get_unit_by_symbol(&self, symbol: &str) -> Option<&Unit> {
        let matches: Vec<&Unit> = self
            .categories
            .iter()
            .filter_map(|category| category.get_unit_by_symbol(symbol))
            .collect();
        if matches.len() == 1 {
            Some(matches[0])
        } else {
            None
        }
    }

    pub fn get_defined_unit(&self, name: &str) -> Option<&Unit> {
        self.get_unit_by_symbol(name)
    }

    pub fn convert_by_symbol(
        &self,
        value: &Number,
        from_symbol: &str,
        to_symbol: &str,
        currencies: &CurrencyManager,
    ) -> Option<Number> {
        for category in &self.categories {
            let from = category.get_unit_by_symbol(from_symbol);
            let to = category.get_unit_by_symbol(to_symbol);
            if let (Some(from), Some(to)) = (from, to) {
                return category.convert(value, from, to, currencies);
            }
        }
        None
    }
}

fn category(name: &'static str, display_name: &'static str) -> UnitCategory {
    UnitCategory {
        name,
        display_name,
        units: Vec::new(),
    }
}

fn evaluate(expression: &str, value: &Number) -> Option<Number> {
    let mut calculator = crate::Calculator::new();
    calculator.set_variable("x", value.clone());
    calculator.eval(expression).ok()
}

const DIGITAL_STORAGE: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "kilobit",
        "Kilobits",
        "1000x/8",
        "8x/1000",
        &["kilobit", "kilobits", "kb", "Kb"],
    ),
    (
        "kilobyte",
        "Kilobytes",
        "1000x",
        "x/1000",
        &["kilobyte", "kilobytes", "kB", "KB"],
    ),
    (
        "kibibit",
        "Kibibits",
        "1024x/8",
        "8x/1024",
        &["kibibit", "kibibits", "Kib"],
    ),
    (
        "kibibyte",
        "Kibibytes",
        "1024x",
        "x/1024",
        &["kibibyte", "kibibytes", "KiB"],
    ),
    (
        "megabit",
        "Megabits",
        "1000000x/8",
        "8x/1000000",
        &["megabit", "megabits", "Mb"],
    ),
    (
        "megabyte",
        "Megabytes",
        "1000000x",
        "x/1000000",
        &["megabyte", "megabytes", "MB"],
    ),
    (
        "mebibit",
        "Mebibits",
        "1048576x/8",
        "8x/1048576",
        &["mebibit", "mebibits", "Mib"],
    ),
    (
        "mebibyte",
        "Mebibytes",
        "1048576x",
        "x/1048576",
        &["mebibyte", "mebibytes", "MiB"],
    ),
    (
        "gigabit",
        "Gigabits",
        "1000000000x/8",
        "8x/1000000000",
        &["gigabit", "gigabits", "Gb"],
    ),
    (
        "gigabyte",
        "Gigabytes",
        "1000000000x",
        "x/1000000000",
        &["gigabyte", "gigabytes", "GB"],
    ),
    (
        "gibibit",
        "Gibibits",
        "1073741824x/8",
        "8x/1073741824",
        &["gibibit", "gibibits", "Gib"],
    ),
    (
        "gibibyte",
        "Gibibytes",
        "1073741824x",
        "x/1073741824",
        &["gibibyte", "gibibytes", "GiB"],
    ),
    (
        "terabit",
        "Terabits",
        "1000000000000x/8",
        "8x/1000000000000",
        &["terabit", "terabits", "Tb"],
    ),
    (
        "terabyte",
        "Terabytes",
        "1000000000000x",
        "x/1000000000000",
        &["terabyte", "terabytes", "TB"],
    ),
    (
        "tebibit",
        "Tebibits",
        "1099511627776x/8",
        "8x/1099511627776",
        &["tebibit", "tebibits", "Tib"],
    ),
    (
        "tebibyte",
        "Tebibytes",
        "1099511627776x",
        "x/1099511627776",
        &["tebibyte", "tebibytes", "TiB"],
    ),
    (
        "petabit",
        "Petabits",
        "1000000000000000x/8",
        "8x/1000000000000000",
        &["petabit", "petabits", "Pb"],
    ),
    (
        "petabyte",
        "Petabytes",
        "1000000000000000x",
        "x/1000000000000000",
        &["petabyte", "petabytes", "PB"],
    ),
    (
        "pebibit",
        "Pebibits",
        "1125899906842624x/8",
        "8x/1125899906842624",
        &["pebibit", "pebibits", "Pib"],
    ),
    (
        "pebibyte",
        "Pebibytes",
        "1125899906842624x",
        "x/1125899906842624",
        &["pebibyte", "pebibytes", "PiB"],
    ),
    (
        "exabit",
        "Exabits",
        "1000000000000000000x/8",
        "8x/1000000000000000000",
        &["exabit", "exabits", "Eb"],
    ),
    (
        "exabyte",
        "Exabytes",
        "1000000000000000000x",
        "x/1000000000000000000",
        &["exabyte", "exabytes", "EB"],
    ),
    (
        "exbibit",
        "Exbibits",
        "1152921504606846976x/8",
        "8x/1152921504606846976",
        &["exbibit", "exbibits", "Eib"],
    ),
    (
        "exbibyte",
        "Exbibytes",
        "1152921504606846976x",
        "x/1152921504606846976",
        &["exbibyte", "exbibytes", "EiB"],
    ),
    (
        "zettabit",
        "Zettabits",
        "1000000000000000000000x/8",
        "8x/1000000000000000000000",
        &["zettabit", "zettabits", "Zb"],
    ),
    (
        "zettabyte",
        "Zettabytes",
        "1000000000000000000000x",
        "x/1000000000000000000000",
        &["zettabyte", "zettabytes", "ZB"],
    ),
    (
        "zebibit",
        "Zebibits",
        "1180591620717411303424x/8",
        "8x/1180591620717411303424",
        &["zebibit", "zebibits", "Zib"],
    ),
    (
        "zebibyte",
        "Zebibytes",
        "1180591620717411303424x",
        "x/1180591620717411303424",
        &["zebibyte", "zebibytes", "ZiB"],
    ),
    (
        "yottabit",
        "Yottabits",
        "1000000000000000000000000x/8",
        "8x/1000000000000000000000000",
        &["yottabit", "yottabits", "Yb"],
    ),
    (
        "yottabyte",
        "Yottabytes",
        "1000000000000000000000000x",
        "x/1000000000000000000000000",
        &["yottabyte", "yottabytes", "YB"],
    ),
    (
        "yobibit",
        "Yobibits",
        "1208925819614629174706176x/8",
        "8x/1208925819614629174706176",
        &["yobibit", "yobibits", "Yib"],
    ),
    (
        "yobibyte",
        "Yobibytes",
        "1208925819614629174706176x",
        "x/1208925819614629174706176",
        &["yobibyte", "yobibytes", "YiB"],
    ),
];
