//! blitz_app(起動バイナリ)の型付きエラー。

use thiserror::Error;

#[path = "error/アプリのウインドウerrorからの変換.rs"]
mod アプリのウインドウerrorからの変換;
#[path = "error/フレームの組み立ての不整合からの変換.rs"]
mod フレームの組み立ての不整合からの変換;
#[path = "error/埋め込みシェーダーの組み立てエラーからの変換.rs"]
mod 埋め込みシェーダーの組み立てエラーからの変換;
#[path = "error/局所可視性エラーからの変換.rs"]
mod 局所可視性エラーからの変換;
#[path = "error/平行投影の完全な描き方の判定失敗の作り方.rs"]
mod 平行投影の完全な描き方の判定失敗の作り方;

// 起動から実行までで起こりうる失敗を表す。
#[derive(Debug, Error)]
pub(crate) enum 起動Error {
    #[error("イベントループの生成・実行に失敗した: {0}")]
    イベントループ失敗(#[from] winit::error::EventLoopError),
    #[error("ウィンドウの生成に失敗した: {0}")]
    ウィンドウ生成失敗(#[from] winit::error::OsError),
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    #[error("クリアカラーの生成に失敗した: {0}")]
    クリアカラー不正(#[from] blitz_render::クリアカラーの生成Error),
    #[error("シェーダー一式の生成に失敗した: {0}")]
    シェーダー一式不正(#[from] blitz_render::シェーダーError),
    #[error("粒子シェーダー一式の生成に失敗した: {0}")]
    粒子シェーダー一式不正(#[from] blitz_render::粒子シェーダーError),
    #[error("粒子素材の生成に失敗した: {0}")]
    粒子素材不正(#[from] blitz_render::粒子素材の生成Error),
    #[error("UIテクスチャ素材の生成に失敗した: {0}")]
    UIテクスチャ素材不正(#[from] blitz_render::UIテクスチャ素材の生成Error),
    #[error("シーン名の生成に失敗した: {0}")]
    シーン名不正(#[from] blitz_engine::アセットIDの生成Error),
    #[error("アセットカタログの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    カタログ読込失敗(blitz_engine::実行時カタログの読み込みError),
    #[error("シーンの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    シーン読込失敗(blitz_engine::実行時シーンの読み込みError),
    #[error("{0}")]
    起動引数不正(#[from] crate::cli::起動引数の解析Error),
    #[error("--local-light-countの指定を読まない世界である: {0}")]
    局所光の件数の上書きを読まない世界(String),
    #[error("高さ場の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    高さ場読込失敗(#[from] blitz_engine::高さ場::高さ場の読み込みError),
    #[error("地表層テクスチャ集の読み込みに失敗した: {0}")]
    地表層テクスチャ集読込失敗(#[from] blitz_engine::地表層テクスチャ集::地表層テクスチャ集の読み込みError),
    #[error("チャンク目録の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    チャンク目録読込失敗(blitz_engine::実行時チャンク目録の読み込みError),
    #[error("チャンクストリーミングの進行に失敗した: {0}")]
    ストリーミング進行失敗(#[from] blitz_engine::ストリーミング調停Error),
    #[error("チャンク目録の差し替えに失敗した: {0}")]
    チャンク目録差し替え失敗(#[from] blitz_engine::チャンク目録の差し替えError),
    #[error("チャンクストリーミングにアセットカタログが必要だが、まだ構築されていない")]
    ストリーミングカタログ未構築,
    #[error("必要チャンク集合の中心をゲームのプレイヤーの大域位置で決める配線だが、そのフレームにゲームが位置を1つも供給しなかった")]
    必要チャンク集合の中心にするプレイヤーの大域位置が未供給,
    #[error("固定経路を組み立てられない: {0}")]
    固定経路不正(#[from] blitz_engine::固定経路の生成Error),
    #[error("チャンク座標(x={}, z={})が準備完了と報告されたのに準備済みデータが無い", .0.x(), .0.z())]
    ストリーミング準備済みデータ不在(blitz_engine::チャンク座標),
    #[error("チャンク座標(x={}, z={})の描画束IDが起動時シーンまたは遠景の予約束IDと衝突する", .0.x(), .0.z())]
    ストリーミング束ID衝突(blitz_engine::チャンク座標),
    #[error("束の描画入力を組み立てられない: {0}")]
    描画入力不正(#[from] blitz_scene_conversion::描画入力の変換Error),
    #[error("スキンメッシュ素材の生成に失敗した: {0}")]
    スキンメッシュ素材不正(#[from] blitz_render::スキンメッシュ素材の生成Error),
    #[error("布の構築に失敗した: {0}")]
    布の構築失敗(#[from] crate::app::布の構築::布の構築Error),
    #[error("シーンのスキン情報が不整合だった: {0}")]
    スキン整合性不正(String),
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
    書き換えの適用を待てなかった(#[from] crate::smoke::書き換えの適用の待ちError),
    #[error("描画束の往復で、レンダラーの布の付け外しが期待と食い違った(期待: {0:?})")]
    布の付け外しの期待外れ(crate::smoke::布の付け外しの期待),
    #[error("そのフレームの露出倍率を組めない: {0}")]
    露出倍率不正(#[from] blitz_appearance::露出倍率Error),
    #[error("世界の形を尋ねる口の実装が答えられない: {0}")]
    世界の形を尋ねる口の失敗(#[from] crate::世界実行def::contract::世界の形を尋ねる口の実装Error),
    #[error("遮蔽で決めた表示距離へカメラを書き換えられない: {0}")]
    カメラの表示距離不正(#[from] blitz_engine::表示距離の書き換えError),
    #[error("このフレームのカメラの操作意図をカメラへ当てられない: {0}")]
    カメラの操作意図の適用不正(#[from] blitz_engine::カメラの操作意図の適用Error),
    #[error("OSの入力から、このフレームのカメラの操作意図の角を作れない: {0}")]
    カメラの操作意図の角が非有限(blitz_math::単位の量の生成Error),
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
