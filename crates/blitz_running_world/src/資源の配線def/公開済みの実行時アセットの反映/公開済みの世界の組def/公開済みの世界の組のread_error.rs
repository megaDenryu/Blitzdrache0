//! @explain @purpose 出力先から公開済みの世界の組を読めなかった理由。どのファイルを読めなかったかを選択肢で分ける。
//! ホストはエラー表示の文言だけを使い、選択肢を場合分けしない。読むものが増えたら選択肢を足すので、`#[non_exhaustive]` を付ける。

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum 公開済みの世界の組のreadError {
    #[error("実行時カタログを読み直せなかった: {0}")]
    カタログ(#[from] blitz_engine::実行時カタログのreadError),
    #[error("実行時チャンク目録を読み直せなかった: {0}")]
    チャンク目録(#[from] blitz_engine::実行時チャンク目録のreadError),
    /// @explain 起動時シーンの格納バイト列を読めなかった(カタログに登録が無いときを含む)。
    #[error("起動時シーンを読み直せなかった: {0}")]
    起動時シーン(#[from] blitz_engine::実行時シーンのreadError),
    #[error("地表層テクスチャ集を読み直せなかった: {0}")]
    地表層テクスチャ集(#[from] blitz_engine::地表層テクスチャ集::地表層テクスチャ集のreadError),
}
