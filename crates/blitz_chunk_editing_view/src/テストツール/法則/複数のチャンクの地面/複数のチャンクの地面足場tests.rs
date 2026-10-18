//! 許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    eprintln!(
        "計測 {} {} 最大誤差 {:e}",
        "crates/blitz_chunk_editing_view/src/テストツール/法則/複数のチャンクの地面.rs",
        "台地に当たった点の許容メートル",
        台地に当たった点の誤差()
    );
}
