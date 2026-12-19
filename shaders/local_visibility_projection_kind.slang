// 局所可視性が深度と画素からビュー空間の位置を戻すときに読む射影の量と、映し方(透視投影と平行投影)ごとに違う3つの式。
// 3つとは、深度と奥行きの対応・正規化装置座標とビュー空間の横と縦の対応・1画素が覆う縦の幅であり、特殊化定数の映し方の番号でこの3つだけを選ぶ。
// 注意: この式は`crates/blitz_render/src/局所可視性補正/位置を戻す射影の量def/透視投影の位置の戻し方.rs`と
// `crates/blitz_render/src/局所可視性補正/位置を戻す射影の量def/平行投影の位置の戻し方.rs`のコピーである。正本はRust側にある。
// 平行投影の横の半分の長さ(縦の半分の長さ×縦横比)の正本は`crates/blitz_math/src/frame/平行投影の量def.rs`の`横の半分の長さ`であり、同じ順で掛ける。
// 透視投影の式は正本と同じ演算の順で書き、順を変えない。順を変えると単精度の丸めが分かれ、遮蔽のバイアスの境界に乗った画素で正本とコピーの答えが食い違う。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

// 映し方の番号。CPU側の`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`と同じ番号であり、一致は`cargo xtask conform`が突き合わせる。
static const uint localVisibilityPerspectiveProjection = 0;
static const uint localVisibilityOrthographicProjection = 1;

// 映し方は、パイプラインを作るときに特殊化定数で受ける。変種ごとに分かれ道が畳まれ、発行のたびに分岐を評価しない。
// 定数の番号はCPU側の`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`の`映し方の特殊化定数の番号`と同じであり、一致はその子のテストが突き合わせる。
[vk::constant_id(0)]
const uint localVisibilityProjectionKind = localVisibilityPerspectiveProjection;

// 即時定数が運ぶ射影の4つの量と、深度を書いた射影が受けた画素内ずらし(正規化装置座標)。並びは即時定数の先頭24バイトである。
// 3つ目は正規化装置座標の縦の1が指すビュー空間の縦の長さを決める倍率であり、透視投影では縦視野角の半角の正接(奥行き1メートルあたりの長さ)、
// 平行投影では映す範囲の縦の長さの半分(奥行きに依らない長さ)である。
struct LocalVisibilityProjectionConstants
{
    float nearClip;
    float farClip;
    float ndcToVerticalScale;
    float aspectRatio;
    float2 pixelJitterNdc;
};

// 位置を戻すのに要る射影の量。即時定数の先頭の射影の量であり、映し方は特殊化定数の`localVisibilityProjectionKind`が持つ。
// 深度はカメラの逆Z規約であり、1が近クリップ面、0が遠クリップ面である。
struct LocalVisibilityProjection
{
    float nearClip;
    float farClip;
    float ndcToVerticalScale;
    float aspectRatio;
    float2 pixelJitterNdc;
};

// 即時定数の射影の量から、位置を戻すのに要る射影の量を作る。
LocalVisibilityProjection localVisibilityProjectionOfConstants(LocalVisibilityProjectionConstants constants)
{
    LocalVisibilityProjection projection;
    projection.nearClip = constants.nearClip;
    projection.farClip = constants.farClip;
    projection.ndcToVerticalScale = constants.ndcToVerticalScale;
    projection.aspectRatio = constants.aspectRatio;
    projection.pixelJitterNdc = constants.pixelJitterNdc;
    return projection;
}

// 平行投影の視点か。特殊化定数の比較であるため、パイプラインを作るときに畳まれる。
bool localVisibilityIsOrthographic(LocalVisibilityProjection projection)
{
    return localVisibilityProjectionKind == localVisibilityOrthographicProjection;
}

// 深度が表すカメラからの奥行き。
// 平行投影の深度は奥行きに線形であり、透視投影の深度は奥行きの逆数に線形である。
float localVisibilityViewDepthOfDepth(LocalVisibilityProjection projection, float depth)
{
    if (localVisibilityIsOrthographic(projection))
    {
        return projection.farClip - depth * (projection.farClip - projection.nearClip);
    }
    return projection.farClip * projection.nearClip / (projection.nearClip + depth * (projection.farClip - projection.nearClip));
}

// ずらしを取り除いた正規化装置座標と奥行きが指す、ビュー空間の横と縦の位置。
float2 localVisibilityViewPlaneOfNdc(LocalVisibilityProjection projection, float2 ndc, float viewDepth)
{
    if (localVisibilityIsOrthographic(projection))
    {
        float halfHeight = projection.ndcToVerticalScale;
        float halfWidth = halfHeight * projection.aspectRatio;
        return float2(ndc.x * halfWidth, -ndc.y * halfHeight);
    }
    return float2(
        ndc.x * projection.ndcToVerticalScale * projection.aspectRatio * viewDepth,
        -ndc.y * projection.ndcToVerticalScale * viewDepth);
}

// カメラからの奥行きが`viewDepth`であるビュー空間の位置が落ちる、ずらしを含まない正規化装置座標。
float2 localVisibilityNdcOfPosition(LocalVisibilityProjection projection, float3 viewPosition, float viewDepth)
{
    if (localVisibilityIsOrthographic(projection))
    {
        float halfHeight = projection.ndcToVerticalScale;
        float halfWidth = halfHeight * projection.aspectRatio;
        return float2(viewPosition.x / halfWidth, -viewPosition.y / halfHeight);
    }
    return float2(
        viewPosition.x / (projection.ndcToVerticalScale * projection.aspectRatio * viewDepth),
        -viewPosition.y / (projection.ndcToVerticalScale * viewDepth));
}

// その奥行きで1画素が覆うビュー空間の縦の幅。透視投影では奥行きに比例し、平行投影では奥行きに依らない。
// 平行投影の`2.0 * 縦の長さの半分`は正本の縦の長さと同じ値になる。2倍と半分はどちらも指数だけを動かし、仮数を丸めないためである。
float localVisibilityVerticalPixelWidth(LocalVisibilityProjection projection, uint2 extent, float viewDepth)
{
    if (localVisibilityIsOrthographic(projection))
    {
        return 2.0 * projection.ndcToVerticalScale / float(extent.y);
    }
    return 2.0 * projection.ndcToVerticalScale * viewDepth / float(extent.y);
}
