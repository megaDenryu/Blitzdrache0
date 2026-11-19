// ビュー定数の唯一の宣言。全シーン描画が同じビューで読む小値(ビュー射影・カメラ相対位置・カメラ前方向・映し方・前フレームのビュー射影・画素内ずらし)だけを持つ。
// 読む側は自分で構造体を書かずにこのモジュールを取り込む。
// 直接照明の値はここに無い。方向光と局所光は照明問い合わせのセットのレコード列が持つ
// (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「分離の形」)。
// CPU側の正本は`crates/blitz_render/src/vulkan/uniform/ビュー定数のバイト列.rs`であり、並びの一致を単体テストが見る。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

// 映し方の番号。CPU側の`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`と同じ番号であり、一致は`cargo xtask conform`が突き合わせる。
static const uint viewPerspectiveProjection = 0;
static const uint viewOrthographicProjection = 1;

struct ViewUniform
{
    // column_major明示(CPU側は列優先配列)。
    column_major float4x4 viewProjection;
    float4 cameraRelativePosition;
    float3 cameraForward;
    uint projectionKind;
    // 今フレームのカメラ大域原点で表し直した、前フレームのずらし無しビュー射影。動きベクトルの材料である。
    column_major float4x4 previousViewProjection;
    // xyが今フレームのずらし付きビュー射影が受けた画素内ずらし(正規化装置座標の横と縦)。zwは未使用である。
    // 動きベクトルはずらしの差分を含まない規約のため、書く側は今フレームの正規化装置座標からこの量を引いて素の位置へ戻す。
    float4 pixelJitter;
};

[[vk::binding(0, 0)]]
ConstantBuffer<ViewUniform> viewUniform;
