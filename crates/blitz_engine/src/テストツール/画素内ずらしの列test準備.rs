//! @explain 画素内ずらしの列の回帰テストが共有する準備。列の全要素を取り出す。

#![allow(clippy::unwrap_used)]

use crate::時間再構成::{try_calc画素を単位とするずらし, ずらしの列の添字};

pub(crate) fn calc列() -> Vec<(f32, f32)> {
    (0..ずらしの列の添字::列の長さ())
        .map(|番号| {
            let ずらし = try_calc画素を単位とするずらし(ずらしの列の添字::try_new(番号).unwrap()).unwrap();
            (ずらし.横(), ずらし.縦())
        })
        .collect()
}
