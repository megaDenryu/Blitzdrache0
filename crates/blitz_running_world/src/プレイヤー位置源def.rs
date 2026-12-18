//! @purpose プレイヤーの大域位置をどこから得るか。位置の出どころで読込順の再現性が変わるため、真偽値でなく選択肢として持つ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum プレイヤー位置源 {
    /// @explain 既定。経路を明示しない指定であり、中心にする位置は遊ぶゲームで決まる。
    カメラ視点,
    /// @explain `--streaming-route`の指定。描画機会の番号から決まる固定経路を使い、実行のたびに同じ位置列を得る。
    固定経路,
    /// @explain @coupled `--instance-stream-route`の指定(`cargo xtask instance-stream`が渡す)。中心から始めて半径2を全件先読みし、静止後に境界とLOD閾値を横切ったあと、始点まで戻って静止し整定する。
    インスタンスストリーム経路,
}
