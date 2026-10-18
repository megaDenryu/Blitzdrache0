//! 欄の数値の範囲の法則は、下限が上限を超える範囲と非数の端を、置き換える順に依らず型付きのエラーで拒み、値の置き換えが範囲を保つことを守る。

use crate::{欄の数値, 欄の数値の置き換えError};

#[test]
fn 下限と上限が等しい値は通り下限と上限と値をそのまま読める() {
    let Ok(数値) = 欄の数値::new(1.5).try_with下限(-2.0).and_then(|数値| 数値.try_with上限(-2.0)) else {
        panic!("下限と上限が等しい値は通る");
    };
    assert_eq!((数値.値(), 数値.下限(), 数値.上限()), (1.5, Some(-2.0), Some(-2.0)));
    assert_eq!((欄の数値::new(3.0).値(), 欄の数値::new(3.0).下限(), 欄の数値::new(3.0).上限()), (3.0, None, None));
}

#[test]
fn 下限が上限を超える値は下限から置き換えても上限から置き換えても拒む() {
    let 超える = 欄の数値の置き換えError::下限が上限を超える { 下限: 5.0, 上限: 4.0 };
    assert_eq!(欄の数値::new(0.0).try_with下限(5.0).and_then(|数値| 数値.try_with上限(4.0)), Err(超える));
    assert_eq!(欄の数値::new(0.0).try_with上限(4.0).and_then(|数値| 数値.try_with下限(5.0)), Err(超える));
}

#[test]
fn 下限か上限が非数なら拒む() {
    assert_eq!(欄の数値::new(0.0).try_with下限(f64::NAN), Err(欄の数値の置き換えError::範囲の端が数でない));
    assert_eq!(欄の数値::new(0.0).try_with上限(f64::NAN), Err(欄の数値の置き換えError::範囲の端が数でない));
    assert_eq!(欄の数値::new(0.0).try_with上限(1.0).and_then(|数値| 数値.try_with下限(f64::NAN)), Err(欄の数値の置き換えError::範囲の端が数でない));
}

#[test]
fn 値の置き換えは下限と上限を保つ() {
    let Ok(数値) = 欄の数値::new(1.0).try_with下限(0.0).and_then(|数値| 数値.try_with上限(10.0)) else {
        panic!("下限が上限以下の値は通る");
    };
    let 置き換えた = 数値.with値(7.5);
    assert_eq!((置き換えた.値(), 置き換えた.下限(), 置き換えた.上限()), (7.5, Some(0.0), Some(10.0)));
}
