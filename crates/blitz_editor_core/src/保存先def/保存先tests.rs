//! 保存先が拡張子を補う規則と、拡張子で終わるかの判定を確かめる試験。

#![allow(clippy::unwrap_used)]

use blitz_file::絶対ファイルパス;

use super::保存先;
use crate::ファイルの拡張子;

fn 名前の保存先(名前: &str) -> 保存先 {
    保存先::new(絶対ファイルパス::try_from起動引数(名前).unwrap())
}

#[test]
fn 拡張子の無い名前には拡張子を足し同じ拡張子の名前はそのままにし別の拡張子の名前には後ろへ足す() {
    let 試験の拡張子 = ファイルの拡張子::new("blitzchunk");
    let 補う = |名前: &str| 名前の保存先(名前).拡張子を補った保存先(&試験の拡張子).ファイルの名前の表記();
    assert_eq!(補う("丘"), "丘.blitzchunk");
    assert_eq!(補う("丘.blitzchunk"), "丘.blitzchunk");
    assert_eq!(補う("丘.txt"), "丘.txt.blitzchunk");
}

#[test]
fn 拡張子で終わるかは最後の拡張子だけを比べる() {
    let 試験の拡張子 = ファイルの拡張子::new("blitzchunk");
    let 終わるか = |名前: &str| 名前の保存先(名前).拡張子で終わるか(&試験の拡張子);
    assert!(終わるか("丘.blitzchunk"));
    assert!(終わるか("丘.txt.blitzchunk"));
    assert!(!終わるか("丘"));
    assert!(!終わるか("丘.blitzchunk.txt"));
    assert!(!終わるか("丘blitzchunk"));
}
