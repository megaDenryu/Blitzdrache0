//! @explain @purpose 開発用の画面が描くために本体から受け取る、読み取り専用の値の組。本体が重ねる描画機会のときだけ作る。
//! パス別GPU時間・検証層の指摘件数・移動とカメラの計器は、重ねる描画機会の始めに同時に作られ、描画機会の終わりに同時に消えるため、1つの値にまとめる。

use blitz_design::M不変Data;
use blitz_render::パス時間の分布::パス時間の分布;
use blitz_world_execution::ホストが使う名前::移動とカメラの計器;

use super::表示設定;

#[derive(Clone)]
pub struct 開発用の画面の材料 {
    パス別gpu時間list: Vec<(&'static str, パス時間の分布)>, // パス名ごとの移動平均GPU時間(ミリ秒)。計測非対応なら空
    検証層の指摘件数: u64,                                  // これまでの検証層のエラー・警告合計件数
    移動とカメラの計器: Option<移動とカメラの計器>,         // ゲームを遊ばない起動ではNone
    表示設定: 表示設定,                                     // 今の露出とブレンド
}

impl M不変Data for 開発用の画面の材料 {}

impl 開発用の画面の材料 {
    pub(crate) fn from計測と計器と表示設定(
        パス別gpu時間list: Vec<(&'static str, パス時間の分布)>, 検証層の指摘件数: u64, 移動とカメラの計器: Option<移動とカメラの計器>, 表示設定: 表示設定
    ) -> Self {
        Self {
            パス別gpu時間list,
            検証層の指摘件数,
            移動とカメラの計器,
            表示設定,
        }
    }

    /// @explain パス名ごとの移動平均GPU時間。計測に対応しない環境では空である。
    pub fn パス別gpu時間list(&self) -> &[(&'static str, パス時間の分布)] {
        &self.パス別gpu時間list
    }

    /// @explain これまでの検証層のエラー・警告の合計件数。
    pub fn 検証層の指摘件数(&self) -> u64 {
        self.検証層の指摘件数
    }

    /// @explain 移動とカメラの計器。ゲームを遊ばない起動ではNoneになる。
    pub fn 移動とカメラの計器(&self) -> Option<&移動とカメラの計器> {
        self.移動とカメラの計器.as_ref()
    }

    pub fn 表示設定(&self) -> 表示設定 {
        self.表示設定
    }
}
