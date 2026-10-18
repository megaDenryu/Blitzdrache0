//! 保存先の拡張子の法則は、拡張子を補った保存先がその拡張子で終わり、もう一度補っても変わらないことを守る。
#![allow(clippy::unwrap_used)]

use blitz_file::絶対ファイルパス;

use crate::{ファイルの拡張子, 保存先};

fn 名前の保存先(名前: &str) -> 保存先 {
    保存先::new(絶対ファイルパス::try_from起動引数(名前).unwrap())
}

#[test]
fn 拡張子の無い名前には拡張子を足し同じ拡張子の名前はそのままにし別の拡張子の名前には後ろへ足す() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let 補う = |名前: &str| 名前の保存先(名前).拡張子を補った保存先(&拡張子).ファイルの名前の表記();
    assert_eq!(補う("丘"), "丘.blitzchunk");
    assert_eq!(補う("丘.blitzchunk"), "丘.blitzchunk");
    assert_eq!(補う("丘.txt"), "丘.txt.blitzchunk");
}

#[test]
fn 拡張子を補った保存先は拡張子で終わり補い直しても変わらない() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    for 名前 in ["丘", "丘.blitzchunk", "丘.txt", "丘.blitzchunk.txt", "丘blitzchunk"] {
        let 補った = 名前の保存先(名前).拡張子を補った保存先(&拡張子);
        assert!(補った.拡張子で終わるか(&拡張子), "{名前}");
        let 補った名前 = 補った.ファイルの名前の表記();
        assert_eq!(補った.拡張子を補った保存先(&拡張子).ファイルの名前の表記(), 補った名前, "{名前}");
    }
}

#[test]
fn 拡張子で終わるかは最後の拡張子だけを比べる() {
    let 拡張子 = ファイルの拡張子::new("blitzchunk");
    let 終わるか = |名前: &str| 名前の保存先(名前).拡張子で終わるか(&拡張子);
    assert!(終わるか("丘.blitzchunk"));
    assert!(終わるか("丘.txt.blitzchunk"));
    assert!(!終わるか("丘"));
    assert!(!終わるか("丘.blitzchunk.txt"));
    assert!(!終わるか("丘blitzchunk"));
}
