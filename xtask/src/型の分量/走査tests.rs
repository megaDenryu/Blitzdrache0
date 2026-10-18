//! 1ファイルの走査が何を観測にするかのテスト。列挙の選択肢の数え方を固定する。
#![allow(clippy::unwrap_used)]

use super::observation::観測;
use super::scan::走査する;
use super::宣言の分量def::宣言の分量;

const 列挙の例: &str = "pub enum 破れ {
    #[error(\"長さ{実際}が期待{期待}と一致しない\")]
    長さ不一致 { 期待: usize, 実際: usize },
    範囲外(u32),
    位置ずれ {
        番号: usize,
        差: i32,
    },
}
";

#[test]
fn 列挙は選択肢の数を数え選択肢の中のフィールドは数えない() {
    let 観測一覧 = 走査する(列挙の例);
    assert!(matches!(
        &観測一覧[0],
        観測::型定義 {
            型名,
            分量: 宣言の分量::列挙の選択肢数(3),
        } if 型名 == "破れ"
    ));
}
