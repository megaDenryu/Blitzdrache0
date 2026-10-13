// 簡単な描き方の背景の色。簡単な陰影のシーン描画の後・粒子の前に、視点の色の画像のうち深度が一番遠い値(逆向き深度の0)のままの画素へ、全画面三角形で背景の色を書く。
// 画素の限定はパイプラインの深度の比較(EQUAL。書き込みは切る)が担う。全画面三角形はクリップ座標のz=0、w=1、すなわち深度0ちょうどを出すため、
// シーンが1つでも深度を書いた画素(必ず0より大きい)では比較が成り立たない。
// 背景の色はsRGBで符号化した値で受け取り、線形へ戻して書く。仕上げ(`simple_finish.slang`)は各成分を0から1へ収めるだけで、提示画像の書き込みがsRGBへ符号化し直すため、
// 提示画像には受け取った値がそのまま出る。粒子はこのパスの後に描くため、背景の色の上に重なる。
// CPU側の正本は`crates/blitz_render/src/vulkan/frame/record/簡単な描き方のパス/簡単な描き方の背景の色パス.rs`(即時定数の並び)である。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

struct BackgroundPush
{
    // sRGBで符号化した赤・緑・青を0から1へ写した値。4つ目は使わない。
    float4 colorSrgb;
};

[[vk::push_constant]]
BackgroundPush backgroundPush;

float3 backgroundSrgbToLinear(float3 srgb)
{
    float3 lower = srgb / 12.92;
    float3 higher = pow((srgb + 0.055) / 1.055, 2.4);
    float3 cutoff = step(float3(0.04045, 0.04045, 0.04045), srgb);
    return lerp(lower, higher, cutoff);
}

[shader("vertex")]
float4 vertexMain(uint vertexID : SV_VertexID) : SV_Position
{
    // 全画面三角形: 頂点ID 0,1,2 をクリップ座標 (-1,-1),(3,-1),(-1,3) に写し、深度は0(逆向き深度の遠)に置く。
    float2 corner = float2(float((vertexID << 1) & 2), float(vertexID & 2));
    return float4(corner * 2.0 - 1.0, 0.0, 1.0);
}

[shader("fragment")]
float4 fragmentMain() : SV_Target
{
    return float4(backgroundSrgbToLinear(backgroundPush.colorSrgb.rgb), 1.0);
}
