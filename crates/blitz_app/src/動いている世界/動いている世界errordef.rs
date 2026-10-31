//! 動いている世界の木が返す型付きエラー。木の中のコードが作る失敗だけを持ち、起動引数や`blitz_app`の他の部品の失敗を含めない。
//! `起動Error`はこの型を`#[error(transparent)]`の選択肢で包み、文言を変えない。木の中だけが作る選択肢は`起動Error`へ置かず、
//! 木の外も作る選択肢は両方に同じ文言で持つ。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 動いている世界Error {
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    #[error("遮蔽で決めた表示距離へカメラを書き換えられない: {0}")]
    カメラの表示距離不正(#[from] blitz_engine::表示距離の書き換えError),
    #[error("シーン名の生成に失敗した: {0}")]
    シーン名不正(#[from] blitz_engine::アセットIDの生成Error),
    #[error("シーンの読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    シーン読込失敗(blitz_engine::実行時シーンの読み込みError),
    #[error("高さ場の読込に失敗した: {0}(`cargo xtask compile-assets`で生成できる)")]
    高さ場読込失敗(#[from] blitz_engine::高さ場::高さ場の読み込みError),
    #[error("チャンク目録の差し替えに失敗した: {0}")]
    チャンク目録差し替え失敗(#[from] blitz_engine::チャンク目録の差し替えError),
    #[error("チャンクストリーミングの進行に失敗した: {0}")]
    ストリーミング進行失敗(#[from] blitz_engine::ストリーミング調停Error),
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
    #[error("地表層テクスチャ集の読み込みに失敗した: {0}")]
    地表層テクスチャ集読込失敗(#[from] blitz_engine::地表層テクスチャ集::地表層テクスチャ集の読み込みError),
    #[error("布の構築に失敗した: {0}")]
    布の構築失敗(#[from] crate::動いている世界::布の構築Error),
    #[error("世界の形を尋ねる口の実装が答えられない: {0}")]
    世界の形を尋ねる口の失敗(#[from] blitz_world_execution::ホストが使う名前::世界の形を尋ねる口の実装Error),
    #[error("スキンメッシュ素材の生成に失敗した: {0}")]
    スキンメッシュ素材不正(#[from] blitz_render::スキンメッシュ素材の生成Error),
    #[error("シーンのスキン情報が不整合だった: {0}")]
    スキン整合性不正(String),
}
