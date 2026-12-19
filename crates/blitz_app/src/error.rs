//! @explain blitz_app(起動バイナリ)の型付きエラー。

use thiserror::Error;

#[path = "error/アプリのウインドウerrorからの変換.rs"]
mod アプリのウインドウerrorからの変換;
#[path = "error/フレームの組み立ての整合の確認errorからの変換.rs"]
mod フレームの組み立ての整合の確認errorからの変換;
#[path = "error/再生の構成値への変換errorからの変換.rs"]
mod 再生の構成値への変換errorからの変換;
#[path = "error/埋め込みシェーダーの組み立てエラーからの変換.rs"]
mod 埋め込みシェーダーの組み立てエラーからの変換;
#[path = "error/局所可視性エラーからの変換.rs"]
mod 局所可視性エラーからの変換;
#[path = "error/平行投影の完全な描き方の判定失敗の作り方.rs"]
mod 平行投影の完全な描き方の判定失敗の作り方;

// @explain 起動から実行までで起こりうる失敗を表す。
#[derive(Debug, Error)]
pub(crate) enum 起動Error {
    #[error(transparent)]
    動いている世界Error(#[from] blitz_running_world::動いている世界Error),
    #[error("イベントループの生成・実行に失敗した: {0}")]
    イベントループ失敗(#[from] winit::error::EventLoopError),
    #[error("ウインドウの生成に失敗した: {0}")]
    ウインドウ生成失敗(#[from] winit::error::OsError),
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    #[error("基準ライティングの上書きが検証を満たさない: {0}")]
    基準ライティング不正(blitz_render::ライティング入力Error),
    #[error("クリアカラーの生成に失敗した: {0}")]
    クリアカラー不正(#[from] blitz_render::クリアカラーの生成Error),
    #[error("シェーダー一式の生成に失敗した: {0}")]
    シェーダー一式不正(#[from] blitz_render::シェーダーError),
    #[error("粒子シェーダー一式の生成に失敗した: {0}")]
    粒子シェーダー一式不正(#[from] blitz_render::粒子シェーダーError),
    #[error("粒子素材の生成に失敗した: {0}")]
    粒子素材不正(#[from] blitz_render::粒子素材の生成Error),
    #[error("UIテクスチャの更新の生成に失敗した: {0}")]
    UIテクスチャの更新の生成失敗(#[from] blitz_display::アプリのウインドウdef::UIテクスチャの更新の生成Error),
    #[error("アセットカタログの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    カタログ読込失敗(#[from] blitz_engine::実行時カタログのreadError),
    #[error("シーンの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    シーン読込失敗(blitz_engine::実行時シーンのreadError),
    #[error("{0}")]
    起動引数不正(#[from] crate::cli::起動引数の解析Error),
    #[error("--game引数が不正だった: {理由}。選べるのは{選べる名前}である")]
    遊ぶゲームが一覧に無い {
        理由: blitz_world_execution::ホストが使う名前::再生の選択肢の検索Error,
        選べる名前: String,
    },
    #[error("--local-light-countの指定を読まない世界である: {0}")]
    局所光の件数の上書きを読まない世界(String),
    #[error("チャンク目録の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    チャンク目録読込失敗(#[from] blitz_engine::実行時チャンク目録のreadError),
    #[error("フレームダンプに失敗した: {0}")]
    フレームダンプ失敗(String),
    #[error("スモークのシェーダー書き換えに失敗した: {0}")]
    シェーダー書き換え失敗(String),
    #[error("スモークのアセット書き換えに失敗した: {0}")]
    アセット書き換え失敗(String),
    #[error("検証と検収の経路が組んだ描画入力の先頭の視点が、平行投影を受け取らない完全な描き方の透視投影ではない(この経路はゲームの既定の視点の描き方の先頭の視点だけを扱う)")]
    先頭の視点が完全な描き方の透視投影でない,
    #[error("スモークのピクセル判定に失敗した: {0}")]
    ピクセル判定失敗(String),
    #[error("{0}")]
    書き換えの適用を待てなかった(#[from] crate::smoke::書き換えの適用待ちError),
    #[error("そのフレームの露出倍率を組めない: {0}")]
    露出倍率不正(#[from] blitz_appearance::露出倍率Error),
    #[error("XPBDの計測の拘束グラフを作れない: {0}")]
    XPBD計測の拘束グラフ不正(#[from] blitz_sim::拘束グラフ::拘束グラフの生成Error),
    #[error("XPBDの計測素材の生成に失敗した: {0}")]
    XPBD計測素材不正(#[from] blitz_render::xpbdソルバーの計測::XPBD計測素材の生成Error),
    #[error("XPBDの計測の刻み幅を作れない: {0}")]
    XPBD計測の刻み幅不正(#[from] blitz_sim::刻み幅の生成Error),
    #[error("XPBDの計測のコンプライアンスを作れない: {0}")]
    XPBD計測のコンプライアンス不正(#[from] blitz_sim::コンプライアンスの生成Error),
    #[error("XPBDの計測の逆質量を作れない: {0}")]
    XPBD計測の逆質量不正(#[from] blitz_math::質量の生成Error),
}
