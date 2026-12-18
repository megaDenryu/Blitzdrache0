//! @explain GPU継ぎ目検査の対象2チャンクだけへ指定詳細段を適用し、他の常駐チャンクは本番選択器の結果を保つ工程。

use blitz_engine::チャンク座標;
use blitz_render::地形詳細段;

use crate::詳細段継ぎ目検査設定;

pub(super) fn apply検査段(座標: チャンク座標, 通常段: 地形詳細段, 検査: Option<詳細段継ぎ目検査設定>) -> 地形詳細段 {
    let Some(検査) = 検査 else {
        return 通常段;
    };
    if 座標 == 検査.一方座標 {
        検査.一方の詳細段
    } else if 座標 == 検査.他方座標 {
        検査.他方の詳細段
    } else {
        通常段
    }
}
