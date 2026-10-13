// 簡単な描き方の仕上げ。簡単な陰影で描いた色の画像を全画面三角形で標本し、各成分を0から1へ収めて提示画像へ書く。
// 露出も明るさの圧縮のトーンカーブも掛けないのは、簡単な陰影が決まった光で0から1の範囲に近い色を作り、
// 時刻や自動露出で見え方を変えないためである。提示画像はsRGB形式のため、sRGBへの符号化はハードウェアが行う。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」
// 注意: 束縛番号は`crates/blitz_render/src/vulkan/簡単な描き方の資源/仕上げのセットdef.rs`の`仕上げが読む色の束縛番号`と一致させる(`cargo xtask conform`が突き合わせる)。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

[[vk::binding(0, 0)]] Sampler2D simpleColor;

struct VertexOutput
{
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

[shader("vertex")]
VertexOutput vertexMain(uint vertexID : SV_VertexID)
{
    // 全画面三角形: 頂点ID 0,1,2 をクリップ座標 (-1,-1),(3,-1),(-1,3) に写す。uv=(0,0)が画面左上である。
    float2 corner = float2(float((vertexID << 1) & 2), float(vertexID & 2));
    VertexOutput output;
    output.position = float4(corner * 2.0 - 1.0, 0.0, 1.0);
    output.uv = corner;
    return output;
}

[shader("fragment")]
float4 fragmentMain(VertexOutput input) : SV_Target
{
    return float4(saturate(simpleColor.Sample(input.uv).rgb), 1.0);
}
