//! @coupled 配布時に組み立てる側と、雛形を作る側が同じ確認をする。

#[derive(Debug, thiserror::Error)]
pub enum 配布する見た目のreadError {
    /// @explain ヘッダーか検査値を確認できない。
    #[error("見た目の配布データを読めませんでした: {0}")]
    容れ物(#[from] blitz_editor_core::容れ物のreadError),
    /// @explain ヘッダーの名前を読めない。
    #[error("見た目の名前を読めませんでした: {0}")]
    名前(#[from] std::str::Utf8Error),
    /// @explain 名前がファイル名にできない。
    #[error("見た目のファイル名を作れませんでした: {0}")]
    書く場所(#[from] blitz_editor_core::プロジェクトフォルダーからの相対パスの生成Error),
    /// @explain 塊がプレハブでない。
    #[error("見た目のプレハブを読めませんでした: {0}")]
    プレハブ(#[from] blitz_prefab_editing_core::プレハブのreadError),
    #[error("配布データで識別子が重なっています: {0}")]
    識別子の重なり(String),
    #[error("配布データで場所が重なっています: {0}")]
    場所の重なり(String),
    /// @explain 名前、形か参照先が定義と違う。
    #[error("見た目のプレハブの内容が定義と合いません: {0}")]
    定義と合わない(String),
    /// @explain 棚の全定義と、そこから参照する部品の集合とが合わない。
    #[error("配布データが建物・動物とその部品の一式になっていません。")]
    一式の不一致,
}
