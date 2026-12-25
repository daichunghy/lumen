#![cfg(feature = "intl")]

use lumen::{bytecode::Tier, Completion, Engine};

/// Regression tests for #1166:
/// 1. Compact/scientific scaled unit values must not use a singular pattern that drops the number.
/// 2. formatToParts() must localize exponentInteger digits to match format().
#[test]
fn compact_unit_keeps_number_and_exponent_parts_match_format() {
    let source = r#"
        const failures = [];
        const arCompact = new Intl.NumberFormat('ar', {
            style: 'unit',
            unit: 'meter',
            notation: 'compact',
        });
        const got1000 = arCompact.format(1000);
        if (!got1000.includes('متر') || got1000 === 'متر') {
            failures.push('ar compact 1000m dropped number: ' + got1000);
        }
        const got1 = arCompact.format(1);
        if (got1 !== 'متر') {
            failures.push('ar compact 1m expected متر, got: ' + got1);
        }
        const arSciMeter = new Intl.NumberFormat('ar', {
            style: 'unit',
            unit: 'meter',
            notation: 'scientific',
        }).format(1000);
        if (!arSciMeter.includes('متر') || arSciMeter === 'متر') {
            failures.push('ar scientific 1000m dropped number: ' + arSciMeter);
        }
        const arSci = new Intl.NumberFormat('ar', { notation: 'scientific' });
        const fmt = arSci.format(12345);
        const joined = arSci.formatToParts(12345).map(p => p.value).join('');
        if (fmt !== joined) {
            failures.push('ar scientific mismatch: format=' + fmt + ' parts=' + joined);
        }
        failures.join('\n') || 'passed'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}
