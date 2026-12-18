//! @explain @external スキン頂点属性: 1頂点が影響を受けるジョイント添字とその重み(JOINTS_0/WEIGHTS_0)。

/// @contract @external `ジョイント添字`はスキンの`ジョイント一覧`内の添字(トポロジカル順に参照し直し済み)。
/// `ウェイト`は対応する影響度。glTF仕様準拠アセットを信頼し、合計が1に近いことは検査しない
/// (判断42)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct スキン頂点属性 {
    pub ジョイント添字: [u16; 4],
    pub ウェイト: [f32; 4],
}
