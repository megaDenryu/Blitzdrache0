// 画素の位置と深度からビュー空間の量を復元する規約。射影の4つの量と画素内ずらしと映し方だけを持ち、逆行列を持たない。
// 映し方(透視投影と平行投影)で違うのは、深度と奥行きの対応・正規化装置座標とビュー空間の横と縦の対応・1画素が覆う縦の幅の3つだけであり、
// この3つの式だけを映し方で選ぶ。画素の中心・画素内ずらしの足し引き・画面の外と近クリップより手前の判定は映し方に依らない。
// 注意: この式は`crates/blitz_render/src/局所可視性補正/位置を戻す射影の量def/透視投影の位置の戻し方.rs`・`平行投影の位置の戻し方.rs`と
// `crates/blitz_render/src/局所可視性補正/ビュー空間の位置.rs`の写しである。正本はRust側にある。透視投影の式は正本と同じ演算の順で書き、
// 順を変えない。順を変えると単精度の丸めが分かれ、遮蔽のバイアスの境界に乗った画素で正本と写しの答えが食い違う。
// 注意: 正本は正規化装置座標と画素位置の組み立てを倍精度で行い、最後に単精度へ狭める。シェーダーは単精度だけで
// 組むため、最下位のビットが正本と食い違いうる。検収が全画素のバイト一致でなく符号値1段の許容で突き合わせるのは
// この差のためである(`参照: _doc/設計/放射輝度問い合わせ階層.md`「IIaの実装設計」)。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

// 映し方の番号。CPU側の`crates/blitz_render/src/vulkan/局所可視性の資源def/setting.rs`の`映し方の番号`と同じ番号である。
// 参照: 一致は`crates/blitz_render/src/vulkan/局所可視性の資源def/setting/即時定数のレイアウトtests/シェーダーの宣言tests.rs`が確かめる。
static const uint localVisibilityPerspectiveProjection = 0;
static const uint localVisibilityOrthographicProjection = 1;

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

// 位置を戻すのに要る射影の量。即時定数の先頭の射影の量に、即時定数の末尾の映し方の番号を合わせたものである。
// 深度はカメラの逆Z規約であり、1が近クリップ面、0が遠クリップ面である。
struct LocalVisibilityProjection
{
    float nearClip;
    float farClip;
    float ndcToVerticalScale;
    float aspectRatio;
    float2 pixelJitterNdc;
    uint projectionKind;
};

// 即時定数の射影の量と映し方の番号から、位置を戻すのに要る射影の量を作る。
LocalVisibilityProjection localVisibilityProjectionOfConstants(LocalVisibilityProjectionConstants constants, uint projectionKind)
{
    LocalVisibilityProjection projection;
    projection.nearClip = constants.nearClip;
    projection.farClip = constants.farClip;
    projection.ndcToVerticalScale = constants.ndcToVerticalScale;
    projection.aspectRatio = constants.aspectRatio;
    projection.pixelJitterNdc = constants.pixelJitterNdc;
    projection.projectionKind = projectionKind;
    return projection;
}

// 平行投影の視点か。即時定数の値は1回の発行の中で全画素に共通であるため、この分岐は班の中で分かれない。
bool localVisibilityIsOrthographic(LocalVisibilityProjection projection)
{
    return projection.projectionKind == localVisibilityOrthographicProjection;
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

// カメラから見た奥行き。ビュー空間では視線が奥行きの負の向きであるため、符号を反転した値が距離になる。
float localVisibilityCameraDepth(float3 viewPosition)
{
    return -viewPosition.z;
}

// 画素の中心が、ずらしを取り除いた正規化装置座標のどこに当たるか。横は右が正、縦は下が正である。
// 画素内ずらしを引くのは、この画素へ深度を書いた点がずらし込みでこの中心に落ちたためである。
float2 localVisibilityPixelCenterNdc(LocalVisibilityProjection projection, uint2 extent, uint2 pixel)
{
    return float2(
        2.0 * (float(pixel.x) + 0.5) / float(extent.x) - 1.0,
        2.0 * (float(pixel.y) + 0.5) / float(extent.y) - 1.0) - projection.pixelJitterNdc;
}

// 画素の中心と深度が指すビュー空間の位置。
// 前提: 呼び出し元は画素が寸法の内側にあることを確かめている。
float3 localVisibilityRestoredPosition(LocalVisibilityProjection projection, uint2 extent, uint2 pixel, float depth)
{
    float viewDepth = localVisibilityViewDepthOfDepth(projection, depth);
    float2 ndc = localVisibilityPixelCenterNdc(projection, extent, pixel);
    if (localVisibilityIsOrthographic(projection))
    {
        float halfHeight = projection.ndcToVerticalScale;
        return float3(ndc.x * halfHeight * projection.aspectRatio, -ndc.y * halfHeight, -viewDepth);
    }
    return float3(
        ndc.x * projection.ndcToVerticalScale * projection.aspectRatio * viewDepth,
        -ndc.y * projection.ndcToVerticalScale * viewDepth,
        -viewDepth);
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

// その奥行きで1画素が覆うビュー空間の幅。縦と横で違う場合は広い側を採る。
float localVisibilityPixelCoverage(LocalVisibilityProjection projection, uint2 extent, float viewDepth)
{
    float verticalWidth = localVisibilityVerticalPixelWidth(projection, extent, viewDepth);
    float horizontalWidth = verticalWidth * projection.aspectRatio * float(extent.y) / float(extent.x);
    return max(verticalWidth, horizontalWidth);
}

// 実数の位置以下で最大の添字。非数と負は0へ、上限より大きい位置は上限へ張り付ける。
// 正本の`crates/blitz_render/src/numeric/床の添字.rs`が二分探索なのは、Rustに安全な浮動小数から整数への
// 変換が無いためである。シェーダーには床関数と整数への変換があるため、同じ規則を直に書く。
uint localVisibilityFloorIndex(float realPosition, uint maxIndex)
{
    if (isnan(realPosition) || realPosition <= 0.0)
    {
        return 0;
    }
    if (realPosition >= float(maxIndex))
    {
        return maxIndex;
    }
    return min(uint(floor(realPosition)), maxIndex);
}

// カメラからの奥行きが`viewDepth`であるビュー空間の位置が落ちる、ずらしを含まない正規化装置座標。
float2 localVisibilityNdcOfPosition(LocalVisibilityProjection projection, float3 viewPosition, float viewDepth)
{
    if (localVisibilityIsOrthographic(projection))
    {
        float halfHeight = projection.ndcToVerticalScale;
        return float2(viewPosition.x / (halfHeight * projection.aspectRatio), -viewPosition.y / halfHeight);
    }
    return float2(
        viewPosition.x / (projection.ndcToVerticalScale * projection.aspectRatio * viewDepth),
        -viewPosition.y / (projection.ndcToVerticalScale * viewDepth));
}

// その位置が落ちる画素。近クリップ面より手前にある位置と、画面の外へ落ちた位置は偽を返す。
// 範囲へ張り付けて読まないのは、画面端の画素が端の1列を何度も遮蔽物として数え、画面の縁に暗い帯が出るためである。
bool localVisibilityPixelOfPosition(
    LocalVisibilityProjection projection, uint2 extent, float3 viewPosition, out uint2 pixel)
{
    pixel = uint2(0, 0);
    float viewDepth = localVisibilityCameraDepth(viewPosition);
    if (!isfinite(viewDepth) || viewDepth < projection.nearClip)
    {
        return false;
    }
    // 射影が受けた画素内ずらしぶん、画面上の落ちどころが動く。復元の向きと符号が逆になる。
    float2 ndc = localVisibilityNdcOfPosition(projection, viewPosition, viewDepth) + projection.pixelJitterNdc;
    float realX = (ndc.x + 1.0) * 0.5 * float(extent.x);
    float realY = (ndc.y + 1.0) * 0.5 * float(extent.y);
    if (!isfinite(realX) || realX < 0.0 || realX >= float(extent.x) || !isfinite(realY) || realY < 0.0 || realY >= float(extent.y))
    {
        return false;
    }
    pixel = uint2(localVisibilityFloorIndex(realX, extent.x - 1), localVisibilityFloorIndex(realY, extent.y - 1));
    return true;
}
