//! プレイヤーの大域位置をどこから得るか。位置の出どころで読込順の再現性が変わるため、真偽値でなく選択肢として持つ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum プレイヤー位置源 {
    カメラ視点,                 // 既定。経路を明示しない指定であり、中心にする位置は遊ぶゲームで決まる(`crates/blitz_app/src/動いている世界/streaming/route.rs`)
    固定経路,                   // --streaming-route指定。描画機会の番号から決まる固定経路を使い、実行のたびに同じ位置列を得る
    大規模世界定点巡回経路,     // 参照: cargo xtask ow3-dod専用。中心から始めて半径2を全件先読みし、静止後に境界とLOD閾値を横切る
    インスタンスストリーム経路, // 参照: cargo xtask instance-stream専用。大規模世界定点巡回経路と同じ先読みと横断のあと、始点まで戻って静止し整定する
}
