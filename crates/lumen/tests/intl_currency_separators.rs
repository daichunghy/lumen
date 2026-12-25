#![cfg(feature = "intl")]

use lumen::{bytecode::Tier, Completion, Engine};

/// Locales whose plain-number and currency separators differ (plus de-AT currency placement).
/// Expected strings match Node v22/v24 Intl.NumberFormat output.
#[test]
fn number_and_currency_separators_for_split_locales() {
    let source = r#"
        const cases = [
            ['en-CH', "1'234'567.5", "CHF\u00a01'234'567.50"],
            ['de-AT', "1\u00a0234\u00a0567,5", "CHF\u00a01.234.567,50"],
            ['fr-CH', "1'234'567,5", "1'234'567.50\u00a0CHF"],
            ['pt-CV', "1\u00a0234\u00a0567,5", "1\u00a0234\u00a0567$50\u00a0CHF"],
        ];
        const failures = [];
        for (const [locale, wantNum, wantCur] of cases) {
            const gotNum = new Intl.NumberFormat(locale).format(1234567.5);
            if (gotNum !== wantNum) {
                failures.push(locale + ' number: ' + gotNum + ' != ' + wantNum);
            }
            const curFmt = new Intl.NumberFormat(locale, { style: 'currency', currency: 'CHF' });
            const gotCur = curFmt.format(1234567.5);
            if (gotCur !== wantCur) {
                failures.push(locale + ' currency: ' + gotCur + ' != ' + wantCur);
            }
            const joined = curFmt.formatToParts(1234567.5).map(p => p.value).join('');
            if (joined !== wantCur) {
                failures.push(locale + ' parts: ' + joined + ' != ' + wantCur);
            }
        }
        const deAtEur = new Intl.NumberFormat('de-AT', { style: 'currency', currency: 'EUR' }).format(1234567.5);
        if (deAtEur !== "€\u00a01.234.567,50") {
            failures.push('de-AT EUR: ' + deAtEur);
        }
        const ptCvDec = new Intl.NumberFormat('pt-CV', { style: 'currency', currency: 'CHF' })
            .formatToParts(1234567.5)
            .find(p => p.type === 'decimal')?.value;
        if (ptCvDec !== '$') {
            failures.push('pt-CV decimal part: ' + ptCvDec);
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
