//! @explain glTF の取り込みを当て、結果を知らせるために層6へ渡す値。

use blitz_editor_view::画面の文;
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブCommand};

pub struct 組んだglTFの取り込み {
    pub コマンド: プレハブCommand,
    /// @explain コマンドが通ったときに出すお知らせの文。
    pub 完了のお知らせの文: 画面の文,
    pub 取り込んだ木の根: ゲームオブジェクトの識別子,
}
