//! @explain エクスプローラーのパネルの変更: パネルの部品が通知する、利用者の操作1つ。画面が `エクスプローラーのパネルの状態` へ当てる。

use blitz_design::{MValueObject, M不変Data};

/// @explain エクスプローラーのパネルの変更とは、エクスプローラーのパネルの上で利用者が行った操作のことである。位置は、プロジェクトフォルダーからの相対パスを斜線で区切った表記で指す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum エクスプローラーのパネルの変更 {
    /// @explain 行を左ボタンで1回押した。
    行を押した(String),
    /// @explain @purpose 名前と区別して、開閉の記号を押した。
    開閉を押した(String),
    /// @explain プロジェクトの直下に戻す。
    直下を押した,
    名前を変え始めた(String),
    /// @explain Enter または欄からの移動で名前を決めた。
    名前を決めた(String),
    /// @explain その行と一緒に消えるものを示す。
    消すか確かめる(String),
    確認して消すを押した,
    やめた,
    /// @explain 行をフォルダーか直下へ落とした。
    フォルダーに落とした(String, blitz_editor_core::プロジェクトの置き先),
    /// @explain 行の場所に新しいフォルダーを作る。
    フォルダーを作るを押した(String),
    絞り込みを入力した(String),
    取り直すを押した,
    開くを押した(String),
    OSのエクスプローラーで表示するを押した(String),
    /// @explain 行の右クリックのメニューの「新しく作る: 種類」を押した。行の表記と、種類の列の中の位置を持つ。
    新しく作るを押した(String, usize),
    参照元を探すを押した(String),
    参照元の行を押した(String),
    木へ戻るを押した,
}

impl M不変Data for エクスプローラーのパネルの変更 {}
impl MValueObject for エクスプローラーのパネルの変更 {}
