//! blitz_app(起動バイナリ)の型付きエラー。

use thiserror::Error;

#[path = "error/埋め込みシェーダーの組み立てエラーからの変換.rs"]
mod 埋め込みシェーダーの組み立てエラーからの変換;
#[path = "error/表示の据え付けエラーからの変換.rs"]
mod 表示の据え付けエラーからの変換;

// 起動から実行までで起こりうる失敗を表す。
#[derive(Debug, Error)]
pub(crate) enum 起動エラー {
    #[error("イベントループの生成・実行に失敗した: {0}")]
    イベントループ失敗(#[from] winit::error::EventLoopError),
    #[error("ウィンドウの生成に失敗した: {0}")]
    ウィンドウ生成失敗(#[from] winit::error::OsError),
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーエラー),
    #[error("クリアカラーの生成に失敗した: {0}")]
    クリアカラー不正(#[from] blitz_render::クリアカラーエラー),
    #[error("地表層テクスチャ集を持たない世界のシーンに、地表の層の重ね合わせの材質があった")]
    地表層テクスチャ集を持たない世界の地表材質,
    #[error("地表層テクスチャ集の読み込みに失敗した: {0}")]
    地表層テクスチャ集読込失敗(#[from] blitz_engine::surface_layer_textures::地表層テクスチャ集読込エラー),
    #[error("シェーダー一式の生成に失敗した: {0}")]
    シェーダー一式不正(#[from] blitz_render::シェーダー一式エラー),
    #[error("粒子シェーダー一式の生成に失敗した: {0}")]
    粒子シェーダー一式不正(#[from] blitz_render::粒子シェーダー一式エラー),
    #[error("粒子素材の生成に失敗した: {0}")]
    粒子素材不正(#[from] blitz_render::粒子素材エラー),
    #[error("表面流初期状態の生成に失敗した: {0}")]
    表面流の計算条件不正(#[from] blitz_sim::表面流の計算条件エラー),
    #[error("テクスチャ素材の生成に失敗した: {0}")]
    テクスチャ素材不正(#[from] blitz_render::テクスチャ素材エラー),
    #[error("UIテクスチャ素材の生成に失敗した: {0}")]
    UIテクスチャ素材不正(#[from] blitz_render::UIテクスチャ素材エラー),
    #[error("マテリアル素材の生成に失敗した: {0}")]
    マテリアル素材不正(#[from] blitz_render::マテリアル素材エラー),
    #[error("シーン名の生成に失敗した: {0}")]
    シーン名不正(#[from] blitz_engine::アセットIDエラー),
    #[error("アセットカタログの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    カタログ読込失敗(blitz_engine::実行時カタログ読込エラー),
    #[error("シーンの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    シーン読込失敗(blitz_engine::実行時シーン読込エラー),
    #[error("{0}")]
    起動引数不正(#[from] crate::cli::起動引数エラー),
    #[error("--local-light-countの指定を読まない世界である: {0}")]
    局所光の件数の上書きを読まない世界(String),
    #[error("高さ場の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    高さ場読込失敗(#[from] blitz_engine::height_field::高さ場読込エラー),
    #[error("チャンク目録の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    チャンク目録読込失敗(blitz_engine::実行時チャンク目録読込エラー),
    #[error("チャンクストリーミングの進行に失敗した: {0}")]
    ストリーミング進行失敗(#[from] blitz_engine::ストリーミング調停エラー),
    #[error("チャンク目録の差し替えに失敗した: {0}")]
    チャンク目録差し替え失敗(#[from] blitz_engine::チャンク目録差し替えエラー),
    #[error("チャンクストリーミングにアセットカタログが必要だが、まだ構築されていない")]
    ストリーミングカタログ未構築,
    #[error("必要チャンク集合の中心をゲームのプレイヤーの大域位置で決める配線だが、そのフレームにゲームが位置を1つも供給しなかった")]
    必要チャンク集合の中心にするプレイヤーの大域位置が未供給,
    #[error("固定経路を組み立てられない: {0}")]
    固定経路不正(#[from] blitz_engine::固定経路エラー),
    #[error("チャンク座標(x={}, z={})が準備完了と報告されたのに準備済みデータが無い", .0.x(), .0.z())]
    ストリーミング準備済みデータ不在(blitz_engine::チャンク座標),
    #[error("チャンク座標(x={}, z={})の描画束IDが起動時シーンまたは遠景の予約束IDと衝突する", .0.x(), .0.z())]
    ストリーミング束ID衝突(blitz_engine::チャンク座標),
    #[error("束の描画入力を組み立てられない: {0}")]
    描画入力不正(#[from] crate::app::scene_load::描画入力エラー),
    #[error("スキンメッシュ素材の生成に失敗した: {0}")]
    スキンメッシュ素材不正(#[from] blitz_render::スキンメッシュ素材エラー),
    #[error("布の生成に失敗した: {0}")]
    布生成失敗(#[from] blitz_sim::布生成エラー),
    #[error("布素材の生成に失敗した: {0}")]
    布素材不正(#[from] blitz_render::布素材エラー),
    #[error("シーンのスキン情報が不整合だった: {0}")]
    スキン整合性不正(String),
    #[error("フレームダンプに失敗した: {0}")]
    フレームダンプ失敗(String),
    #[error("スモークのシェーダー書き換えに失敗した: {0}")]
    シェーダー書き換え失敗(String),
    #[error("スモークのアセット書き換えに失敗した: {0}")]
    アセット書き換え失敗(String),
    #[error("スモークのピクセル判定に失敗した: {0}")]
    ピクセル判定失敗(String),
    #[error("そのフレームの露出倍率を組めない: {0}")]
    露出倍率不正(#[from] blitz_appearance::露出倍率エラー),
    #[error("世界の形を尋ねる口の実装が答えられない: {0}")]
    世界の形を尋ねる口の失敗(#[from] crate::world_execution::contract::世界の形を尋ねる口の実装エラー),
    #[error("遮蔽で決めた表示距離をカメラへ据えられない: {0}")]
    カメラの表示距離不正(#[from] blitz_engine::表示距離エラー),
    #[error("XPBDの計測の拘束グラフを作れない: {0}")]
    XPBD計測の拘束グラフ不正(#[from] blitz_sim::constraint_graph::拘束グラフエラー),
    #[error("XPBDの計測素材の生成に失敗した: {0}")]
    XPBD計測素材不正(#[from] blitz_render::xpbd_solver_bench_probe::XPBD計測素材エラー),
    #[error("XPBDの計測の刻み幅を作れない: {0}")]
    XPBD計測の刻み幅不正(#[from] blitz_sim::刻み幅エラー),
    #[error("XPBDの計測のコンプライアンスを作れない: {0}")]
    XPBD計測のコンプライアンス不正(#[from] blitz_sim::コンプライアンスエラー),
    #[error("布の曲げのコンプライアンスを作れない: {0}")]
    布の曲げのコンプライアンス不正(#[from] blitz_sim::曲げのコンプライアンスエラー),
    #[error("XPBDの計測の逆質量を作れない: {0}")]
    XPBD計測の逆質量不正(#[from] blitz_math::質量エラー),
}
