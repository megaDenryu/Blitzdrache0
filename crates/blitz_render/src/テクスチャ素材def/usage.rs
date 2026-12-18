//! @explain @purpose @external テクスチャ用途: そのテクスチャの中身が色か、法線・粗さ等の線形データかの区別。
//! 色でないデータをsRGBとして解釈するとGPU側で不要なガンマ補正がかかり値が歪むため、
//! テクスチャ生成時にVulkanの画像形式選択へ伝える(判断23)。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum テクスチャ用途 {
    色,         // ベースカラー等、人の目に見える色。sRGBの画像形式で解釈する
    線形データ, // metallicRoughness・法線マップ等、色でない量。符号なし正規化の画像形式で解釈する
}
