#[test]
fn run_wycheproof() {
    let test_set = wycheproof::eddsa::TestSet::load(wycheproof::eddsa::TestName::Ed448)
        .expect("error loading wycheproof Ed448 test set");

    for (k, test_group) in test_set.test_groups.into_iter().enumerate() {
        let pk = &test_group.key.pk;
        let Ok(pk_buf) = <[u8; 57]>::try_from(pk.as_slice()) else {
            for test in test_group.tests {
                assert_eq!(test.result, wycheproof::TestResult::Invalid, "group {k}");
            }
            continue;
        };

        for test in test_group.tests {
            let Ok(sig_buf) = <[u8; 114]>::try_from(test.sig.as_slice()) else {
                assert_eq!(
                    test.result,
                    wycheproof::TestResult::Invalid,
                    "tc {}",
                    test.tc_id
                );
                continue;
            };
            let res = libcrux_ed448::verify(&test.msg, &pk_buf, &sig_buf, &[]);
            match test.result {
                wycheproof::TestResult::Valid => res.unwrap_or_else(|_| {
                    panic!("tc {} ({}) should verify", test.tc_id, test.comment)
                }),
                wycheproof::TestResult::Invalid => {
                    res.expect_err(&format!("tc {} ({}) should fail", test.tc_id, test.comment));
                }
                _ => unreachable!(),
            }
        }
    }
}
