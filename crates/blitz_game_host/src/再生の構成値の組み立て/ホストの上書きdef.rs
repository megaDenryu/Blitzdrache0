//! ホストの上書き。起動引数などがシーンの既定と刻みの進め方へ当てる上書きの組であり、どの欄も「既定に従う」の値を持つ。
//! 起動引数が無いときに使う既定の値(ライティングを効かせる・影の一辺解像度・実時間で刻みを進めるなど)の持ち主は、この型と欄の型が上書きを解く1か所である。
//! ホストは既定の値を写して持たない。既定(`Default`)は全部の欄が既定に従う値であり、エディターはこれを渡す。`blitz_app` は起動引数が与えられた欄だけを `with〜` で置き換える。
//! 欄を関心ごとの型(ライティング・見え方・平行移動・選別)へ分けるのは、それぞれの型が自分の上書きを解いて、組む口の材料(基準ライティング・見え方の方式・初期カメラ・描画束の台帳)を作るためである。

#[path = "ホストの上書きdef/ライティングの上書きdef.rs"]
mod ライティングの上書きdef;
#[path = "ホストの上書きdef/入り切りの上書きdef.rs"]
mod 入り切りの上書きdef;
#[path = "ホストの上書きdef/刻みの進め方の上書きdef.rs"]
mod 刻みの進め方の上書きdef;
#[path = "ホストの上書きdef/外すかの上書きdef.rs"]
mod 外すかの上書きdef;
#[path = "ホストの上書きdef/平行移動の上書きdef.rs"]
mod 平行移動の上書きdef;
#[path = "ホストの上書きdef/空の上書きdef.rs"]
mod 空の上書きdef;
#[path = "ホストの上書きdef/自動露出の経過秒の上書きdef.rs"]
mod 自動露出の経過秒の上書きdef;
#[path = "ホストの上書きdef/見え方の上書きdef.rs"]
mod 見え方の上書きdef;
#[path = "ホストの上書きdef/選別の上書きdef.rs"]
mod 選別の上書きdef;

pub use ライティングの上書きdef::ライティングの上書き;
pub use 入り切りの上書きdef::入り切りの上書き;
pub use 刻みの進め方の上書きdef::刻みの進め方の上書き;
pub use 外すかの上書きdef::外すかの上書き;
pub use 平行移動の上書きdef::平行移動の上書き;
pub use 空の上書きdef::空の上書き;
pub use 自動露出の経過秒の上書きdef::自動露出の経過秒の上書き;
pub use 見え方の上書きdef::見え方の上書き;
pub use 選別の上書きdef::選別の上書き;

use blitz_engine::time::{世界時刻, 時間倍率};

/// シーンの既定と刻みの進め方へ当てる上書きの組。既定は全部の欄が既定に従う。
#[derive(Debug, Clone, Copy, Default)]
pub struct ホストの上書き {
    pub(super) ライティング: ライティングの上書き,
    pub(super) 見え方: 見え方の上書き,
    pub(super) 平行移動: 平行移動の上書き,
    pub(super) 選別: 選別の上書き,
    pub(super) 初期時刻: Option<世界時刻>, // 無ければ空の宣言の既定時刻から始める
    pub(super) 時間倍率: Option<時間倍率>, // 無ければ天空の生成条件の既定に従う(既定の倍率は `blitz_appearance` が持つ)
    pub(super) 刻みの進め方: 刻みの進め方の上書き,
    pub(super) 自動露出の経過秒: 自動露出の経過秒の上書き,
}

impl ホストの上書き {
    /// ライティングの上書きを置き換える。
    #[must_use]
    pub fn withライティング(self, ライティング: ライティングの上書き) -> Self {
        Self { ライティング, ..self }
    }

    /// 見え方の上書きを置き換える。
    #[must_use]
    pub fn with見え方(self, 見え方: 見え方の上書き) -> Self {
        Self { 見え方, ..self }
    }

    /// 平行移動の上書きを置き換える。
    #[must_use]
    pub fn with平行移動(self, 平行移動: 平行移動の上書き) -> Self {
        Self { 平行移動, ..self }
    }

    /// 選別の上書きを置き換える。
    #[must_use]
    pub fn with選別(self, 選別: 選別の上書き) -> Self {
        Self { 選別, ..self }
    }

    /// 初期時刻を指定する。
    #[must_use]
    pub fn with初期時刻(self, 初期時刻: 世界時刻) -> Self {
        Self { 初期時刻: Some(初期時刻), ..self }
    }

    /// 時間倍率を指定する。
    #[must_use]
    pub fn with時間倍率(self, 時間倍率: 時間倍率) -> Self {
        Self { 時間倍率: Some(時間倍率), ..self }
    }

    /// 刻みの進め方の上書きを置き換える。
    #[must_use]
    pub fn with刻みの進め方(self, 刻みの進め方: 刻みの進め方の上書き) -> Self {
        Self { 刻みの進め方, ..self }
    }

    /// 自動露出の経過秒の上書きを置き換える。
    #[must_use]
    pub fn with自動露出の経過秒(self, 自動露出の経過秒: 自動露出の経過秒の上書き) -> Self {
        Self { 自動露出の経過秒, ..self }
    }
}
