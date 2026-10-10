// エディター用の重ね描きの層の線と三角形。照明・影・露出・明るさの圧縮を通らず、頂点の色をそのまま画面に出す。
// 頂点の色はsRGBの値であり、線形へ戻して返す。提示画像はSRGB形式であり、書き込みがsRGBへ符号化し直すため、渡した値が画面に出る
// (開発用UIの`ui.slang`と同じ扱いである)。
// シーンの深度より奥の画素は捨てる。深度は添付として結ばず、画素段で読む。シーンを提示画像の中の矩形へ描くとき、深度画像は矩形の寸法であり、
// 提示画像の全面と同じ描画範囲へ添付として結べないためである。深度は逆Z(近いほど大きい)であり、地面に沿った線が地面と同じ深さで
// ちらつかないよう、比べる深度を相対の許容ぶんだけ奥へずらす。
// CPU側の正本は`crates/blitz_render/src/vulkan/重ね描き/重ね描きのプッシュ定数def.rs`(プッシュ定数の並び)と
// `crates/blitz_render/src/vulkan/重ね描き/深度を読むディスクリプタdef.rs`(束縛番号)である。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

struct OverlayPush
{
    // カメラ相対の位置からクリップ空間への、画素内ずらしを含まないビュー射影。column_major明示(CPU側は列優先配列)。
    column_major float4x4 viewProjection;
    // 提示画像の画素の位置から深度画像の画素の位置を得るために引く、シーンを描く矩形の原点。
    int2 depthTexelOffset;
    // 深度を比べるときの相対の許容。シーンの深度にこの比率を掛けたぶんだけ奥にある線も描く。
    float depthRelativeTolerance;
    float padding;
};

[[vk::push_constant]]
OverlayPush overlayPush;

[[vk::binding(0, 0)]]
Texture2D<float> sceneDepth;

struct VertexInput
{
    [[vk::location(0)]] float3 cameraRelativePosition : POSITION;
    [[vk::location(1)]] float4 color : COLOR0;
};

struct VertexOutput
{
    float4 position : SV_Position;
    float4 colorLinear : COLOR0;
};

float3 overlaySrgbToLinear(float3 srgb)
{
    float3 lower = srgb / 12.92;
    float3 higher = pow((srgb + 0.055) / 1.055, 2.4);
    float3 cutoff = step(float3(0.04045, 0.04045, 0.04045), srgb);
    return lerp(lower, higher, cutoff);
}

[shader("vertex")]
VertexOutput vertexMain(VertexInput input)
{
    VertexOutput output;
    output.position = mul(overlayPush.viewProjection, float4(input.cameraRelativePosition, 1.0));
    output.colorLinear = float4(overlaySrgbToLinear(input.color.rgb), input.color.a);
    return output;
}

[shader("fragment")]
float4 fragmentMain(VertexOutput input) : SV_Target
{
    int2 depthTexel = int2(input.position.xy) - overlayPush.depthTexelOffset;
    float sceneZ = sceneDepth.Load(int3(depthTexel, 0));
    if (input.position.z < sceneZ * (1.0 - overlayPush.depthRelativeTolerance))
    {
        discard;
    }
    return input.colorLinear;
}
