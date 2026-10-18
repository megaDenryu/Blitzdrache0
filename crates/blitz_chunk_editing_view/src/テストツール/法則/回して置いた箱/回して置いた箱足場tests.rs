//! 許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    eprintln!(
        "計測 {} {} 最大誤差 {:e}",
        "crates/blitz_chunk_editing_view/src/テストツール/法則/回して置いた箱.rs",
        "角の位置の許容メートル",
        角の位置の成分の誤差()
    );
}
