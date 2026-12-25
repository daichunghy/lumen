//! Arabic CLDR plural unit patterns (zero, one, two, few, many, other) and placeholder-free parts.
#![cfg(feature = "intl")]

use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn arabic_duration_and_unit_plural_forms() {
    let source = r#"
        function same(actual, expected) {
            if (actual !== expected) throw Error('expected ' + expected + ', got ' + actual);
        }

        // Exact reproduction from #996.
        const dfLong = new Intl.DurationFormat('ar', { style: 'long' });
        same(dfLong.format({ years: 1, months: 2 }), 'سنة وشهران');
        same(dfLong.format({ years: 2 }), 'سنتان');
        same(dfLong.format({ weeks: 2 }), 'أسبوعان');
        same(dfLong.format({ days: 2 }), 'يومان');
        same(dfLong.format({ hours: 2 }), 'ساعتان');
        same(dfLong.format({ minutes: 2 }), 'دقيقتان');
        same(dfLong.format({ seconds: 2 }), 'ثانيتان');
        same(dfLong.format({ months: 3 }), '٣ أشهر');
        same(dfLong.format({ months: 11 }), '١١ شهرًا');
        same(dfLong.format({ months: 100 }), '١٠٠ شهر');
        same(dfLong.format({ months: 102 }), '١٠٢ شهر');

        // Placeholder-free patterns emit type "unit", not "currency".
        const durParts = dfLong.formatToParts({ years: 1, months: 2 });
        same(
            durParts.map(p => `${p.type}:${p.value}:${p.unit}`).join('|'),
            'unit:سنة:year|literal: و:undefined|unit:شهران:month'
        );

        const nfMonth = new Intl.NumberFormat('ar', { style: 'unit', unit: 'month', unitDisplay: 'long' });
        same(nfMonth.format(0), '٠ شهر');
        same(nfMonth.format(1), 'شهر');
        same(nfMonth.format(2), 'شهران');
        same(nfMonth.format(3), '٣ أشهر');
        same(nfMonth.format(11), '١١ شهرًا');
        same(nfMonth.format(100), '١٠٠ شهر');
        // Decimal separator localization for Arabic is tracked separately (#1167); verify the plural form.
        same(nfMonth.format(1.5).endsWith(' شهر'), true);
        same(nfMonth.format(-2), 'شهران');
        same(
            nfMonth.formatToParts(2).map(p => `${p.type}:${p.value}`).join('|'),
            'unit:شهران'
        );

        // Compact/scientific scaling must not pick the singular/dual pattern.
        const nfYearCompact = new Intl.NumberFormat('ar', {
            style: 'unit',
            unit: 'year',
            unitDisplay: 'long',
            notation: 'compact',
        });
        same(nfYearCompact.format(1000).includes('١'), true);
        'ok'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "ok", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}
