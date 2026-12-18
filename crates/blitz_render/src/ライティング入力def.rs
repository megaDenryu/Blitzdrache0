//! @contract レンダラーが1フレームのライティングに必要とする安全な入力契約。

use blitz_math::{ワールド, 光源クリップ, 変換, 大域ワールド位置の変換Error};

use crate::cascade::多段設定;

#[path = "ライティング入力def/components.rs"]
mod components;
#[path = "ライティング入力def/shadow.rs"]
mod shadow;
#[path = "ライティング入力def/多段の組み立て.rs"]
mod 多段の組み立て;
#[path = "ライティング入力def/局所光源列def.rs"]
mod 局所光源列def;
#[path = "ライティング入力def/影の落ち方def.rs"]
mod 影の落ち方def;
#[path = "ライティング入力def/方向光入力def.rs"]
mod 方向光入力def;
#[path = "ライティング入力def/点光源の可視性def.rs"]
mod 点光源の可視性def;
#[path = "ライティング入力def/点光源入力def.rs"]
mod 点光源入力def;

pub use components::{ライティング入力Error, 光強度, 光色, 環境光係数};
pub use 局所光源列def::局所光源列;
pub use {shadow::影入力, shadow::影正射影範囲, 影の落ち方def::影の落ち方};
pub use {方向光入力def::方向光入力, 点光源の可視性def::点光源の可視性, 点光源入力def::点光源入力};

/// @explain 1フレームのライティングの入力。`多段設定`は`new`が既定値を入れ、変えるときだけ差し替える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ライティング入力 {
    方向光: 方向光入力,
    局所光源列: 局所光源列,
    環境光: 環境光係数,
    影: 影入力,
    影の落ち方: 影の落ち方,
    多段設定: 多段設定, // 多段の分割と正射影の形を決める設定
    有効: bool,
}

impl ライティング入力 {
    pub fn new(方向光: 方向光入力, 局所光源列: 局所光源列, 環境光: 環境光係数, 影: 影入力, 影の落ち方: 影の落ち方, 有効: bool) -> Self {
        Self {
            方向光,
            局所光源列,
            環境光,
            影,
            影の落ち方,
            多段設定: 多段設定::default(),
            有効,
        }
    }

    pub(crate) fn 方向光(&self) -> 方向光入力 {
        self.方向光
    }

    /// @explain @purpose そのフレームの局所光の全件。件数0の世界も同じ型で表し、光を持たないことを別の状態にしない。
    pub fn 局所光源列(&self) -> 局所光源列 {
        self.局所光源列
    }

    pub(crate) fn 環境光(&self) -> 環境光係数 {
        self.環境光
    }

    pub fn 影注視点(&self) -> blitz_math::大域ワールド位置 {
        self.影.注視点()
    }

    /// @explain @purpose @contract 影の再構築パラメータだけを差し替えた値を返す。光の向き・色・強度を変えずに、影の正射影が覆う範囲だけを
    /// シーンごとに決めるためである。範囲が覆わない対象はシャドウマップに写らず、シャドウパスの可視判定でも落ちる。
    #[must_use]
    pub fn with影(self, 影: 影入力) -> Self {
        Self { 影, ..self }
    }

    /// @explain @purpose 方向光・環境光・影の落ち方だけを差し替えた値を返す。局所光源列・影の正射影範囲・ライティングの有効はそのまま残す。
    /// 時刻から導いた光を、世界が決めた影の範囲と局所光の上へ載せるために使う。
    #[must_use]
    pub fn with光(self, 方向光: 方向光入力, 環境光: 環境光係数, 影の落ち方: 影の落ち方) -> Self {
        Self { 方向光, 環境光, 影の落ち方, ..self }
    }

    pub(crate) fn 影を落とすか(&self) -> bool {
        self.影の落ち方.落とすか()
    }

    /// @explain @purpose @contract @coupled この`ライティング入力`が持つ1つの影の正射影から、与えた原点の相対フレームでライトビュー射影を組み立てる。
    /// 距離区分ごとの行列は`多段::try_距離区分のライトビュー射影`が同じ組立を通して作るため、判定と描画は同じ値を読む(2つの用途が別々に行列を組み立てると、判定に使った視錐台と実際に描く範囲がずれて影が欠ける)。
    /// 公開しているのは、世界が決めた影の正射影から組んだ入力が有効な行列を作れることをエンジン側の検査が確認するためである。
    /// 注意: 呼び出し元は対象の座標と同じカメラ大域原点を渡す責務を負う。
    pub fn try_calcライトビュー射影(&self, 相対フレーム原点: blitz_math::大域ワールド位置) -> Result<変換<ワールド, 光源クリップ>, 大域ワールド位置の変換Error> {
        self.影.try_calcライトビュー射影(self.方向光, 相対フレーム原点)
    }

    pub(crate) fn 有効か(&self) -> bool {
        self.有効
    }
}
