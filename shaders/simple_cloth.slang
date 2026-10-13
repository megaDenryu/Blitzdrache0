// 簡単な描き方の布の描画の画素段。頂点段は布の描画の`cloth_draw.slang`の1本をそのまま組む。
// 布の色と織り目と両面の法線は完全な描き方と同じ式を使い、光だけを決まった光にする。動きベクトルを書かず、照明問い合わせのセット(set3)を読まない。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import cloth_io;
import cloth_shading;
import simple_shading;

[shader("fragment")]
float4 fragmentMain(VertexOutput input, bool isFrontFace: SV_IsFrontFace) : SV_Target
{
    float3 normal = clothSurfaceNormal(input.normal, isFrontFace);
    return float4(simpleShade(clothColor * clothWeave(input.uv), normal), 1.0);
}
