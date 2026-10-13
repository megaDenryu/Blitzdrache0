// 簡単な描き方のシーン描画の画素段。頂点段はシーン描画の`scene.slang`の1本をそのまま組む。
// 材質の基本色と頂点の法線だけを読み、決まった光で照らした色を1枚の色の添付へ書く。動きベクトルを書かないのは、
// 簡単な描き方の視点が時間再構成の資源を持たないためである。ビューとパスのセット(set0)・幾何のセット(set1)・材質のセット(set2)を読み、照明問い合わせのセット(set3)は読まない。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import material_record;
import scene_io;
import scene_surface;
import simple_shading;

// 色合いを掛けない係数。完全な描き方の`scene.slang`の色合いはホットリロードの検証が書き換える対象であり、簡単な描き方はそれに追従しない。
static const float3 simpleNoTint = float3(1.0, 1.0, 1.0);

[shader("fragment")]
float4 fragmentMain(VertexOutput input) : SV_Target
{
    MaterialRecord materialRecord = sceneMaterialRecord();
    float3 albedo = sceneAlbedoOf(materialRecord, input.uv, simpleNoTint);
    return float4(simpleShade(albedo, input.normal), 1.0);
}
