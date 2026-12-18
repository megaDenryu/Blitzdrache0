//! @explain @see プロジェクト保管庫の永続化境界。差し替え可能な保存先の読み書きをtraitとして持ち、
//! 実装は`ファイル保管庫def`(初期実装、プロジェクトフォルダー配下のファイル)が担う。
//! 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断2」

#[path = "storage/response.rs"]
mod response;
#[path = "storage/ファイル保管庫def.rs"]
mod ファイル保管庫def;

use crate::resource::{チャンクの高さ編集, チャンク座標, チャンク構造, マザーハイトマップ, マテリアル台帳, 地表材質の重み, 大域世界構造, 楽曲, 楽曲ID, 資源の確認Error};

pub use ファイル保管庫def::{チャンクのパス, ファイル保管庫, プロジェクトの中のパス};

#[derive(thiserror::Error, Debug)]
pub enum 正本ファイルのreadError {
    #[error("正本ファイルの読み込みに失敗した: {0}")]
    ファイル読み込みに失敗(#[from] std::io::Error),
    #[error("正本ファイルのJSONとしての解釈に失敗した: {0}")]
    Json解釈に失敗(#[from] serde_json::Error),
    #[error("旧版の正本ファイルを最新形式へ移行できない: {0}")]
    旧版移行に失敗(#[from] crate::resource::チャンク構造移行Error),
    #[error("保存済みの楽曲を現在の形へ移行できない: {0}")]
    楽曲の版を移行できない(#[from] crate::resource::楽曲の版の移行Error),
    #[error("置き場のファイル名\"{ファイル名}\"を楽曲IDとして読めない: {説明}")]
    ファイル名を楽曲IDとして読めない { ファイル名: String, 説明: String },
    #[error("置き場のファイル名\"{ファイル名}\"と、正本の中の名乗り\"{名乗り}\"が食い違う")]
    名乗りとファイル名が食い違う { ファイル名: String, 名乗り: String },
    #[error("資源の名乗りから置き場のファイル名を作れない: {0}")]
    名乗りからファイル名を作れない(blitz_file::名前の生成Error),
}

#[derive(thiserror::Error, Debug)]
pub enum 保存要求Error {
    #[error("既存の正本を読めないため上書きを拒む: {0}")]
    既存正本を読めない(#[from] 正本ファイルのreadError),
    #[error("受け取った内容が型契約の不変条件を満たさない: {0}")]
    検証に失敗(#[from] 資源の確認Error),
    #[error("JSONの読み書きに失敗した: {0}")]
    Json処理に失敗(#[from] serde_json::Error),
    #[error("正本ファイルへの書き込みに失敗した: {0}")]
    書き込みに失敗(#[from] std::io::Error),
    #[error("資源の名乗りから置き場のファイル名を作れない: {0}")]
    名乗りからファイル名を作れない(blitz_file::名前の生成Error),
}

/// @proof @explain プロジェクト保管庫とは、編集資源の種別ごとに型付きの読み・確認付き保存のメソッドを持つ、
/// 永続化の差し替え可能な境界のことである。「無し」は`Option`で表す(初回起動はまだ何も無い)。
pub trait プロジェクト保管庫 {
    fn try_大域世界の構造を読む(&self) -> Result<Option<大域世界構造>, 正本ファイルのreadError>;
    fn try_大域世界の構造を検証して保存する(&self, データ: 大域世界構造) -> Result<(), 保存要求Error>;

    /// @explain @purpose @rejected @contract 高さ格子の読みは書き込み済みの生バイト列をそのまま返す。書き込み時点で寸法検証を
    /// 通しているため、読み側で再構成・再検証はしない(実際に使う書き込み時にだけ失敗させる)。
    fn try_大域世界の高さ格子を読む(&self) -> Result<Option<Vec<u8>>, 正本ファイルのreadError>;
    fn try_大域世界の高さ格子を検証して保存する(&self, 格子: マザーハイトマップ) -> Result<(), 保存要求Error>;

    fn try_チャンクの構造を読む(&self, 座標: チャンク座標) -> Result<Option<チャンク構造>, 正本ファイルのreadError>;
    fn try_チャンクの構造を検証して保存する(&self, 座標: チャンク座標, データ: チャンク構造) -> Result<(), 保存要求Error>;

    fn try_チャンクの高さ格子を読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError>;
    fn try_チャンクの高さ格子を検証して保存する(&self, 座標: チャンク座標, 格子: チャンクの高さ編集) -> Result<(), 保存要求Error>;

    fn try_チャンクの材質重みを読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError>;
    fn try_チャンクの材質重みを検証して保存する(&self, 座標: チャンク座標, 重み: 地表材質の重み) -> Result<(), 保存要求Error>;

    fn try_マテリアル台帳を読む(&self) -> Result<Option<マテリアル台帳>, 正本ファイルのreadError>;
    fn try_マテリアル台帳を検証して保存する(&self, データ: マテリアル台帳) -> Result<(), 保存要求Error>;

    /// @contract @purpose @rejected 楽曲は識別子ごとに1件ある。一覧は置き場を数え上げて作るため、台帳の見出しを別に持たない。
    fn try_楽曲の一覧を読む(&self) -> Result<Vec<楽曲ID>, 正本ファイルのreadError>;
    fn try_楽曲を読む(&self, 名乗り: &楽曲ID) -> Result<Option<楽曲>, 正本ファイルのreadError>;
    fn try_楽曲を検証して保存する(&self, データ: 楽曲) -> Result<(), 保存要求Error>;
}
