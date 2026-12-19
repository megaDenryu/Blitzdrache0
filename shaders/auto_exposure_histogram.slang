// 自動露出のヒストグラム集計。光のにじみを加える前の高ダイナミックレンジ中間画像を1画素ずつ読み、ビンと2つの枠へ数え上げる。
// 注意: 集計の定義の正本は`crates/blitz_engine/src/自動露出/aggregation.rs`にあり、ここはそのコピーである。
// アルファは覆いの割合であり、覆いの割合が下限以下の画素(どの色のパスも書かず背景の色が見える画素)はどの枠にも数えない。
// 規則の正本は`crates/blitz_engine/src/自動露出/aggregation.rs`の`覆いのある画素列から集計する`である。空を描く視点では全画素の覆いの割合が1であり、数える画素は変わらない。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import auto_exposure_luminance;
import auto_exposure_scale;

[[vk::binding(0, 0)]] Texture2D<float4> hdrImage;
[[vk::binding(1, 0)]] StructuredBuffer<float> binBoundaries;
[[vk::binding(2, 0)]] RWStructuredBuffer<uint> histogram;

// 集計する高ダイナミックレンジ中間画像の寸法。画像から取ることもできるが、消去パスと同じ寸法を1つの値で配るために即時定数で渡す。
struct HistogramExtent
{
    uint width;
    uint height;
};
[[vk::push_constant]] HistogramExtent histogramExtent;

// 数える画素の覆いの割合の下限。CPU正本`crates/blitz_engine/src/自動露出/hdr画素.rs`の`集計対象の覆いの割合の下限`のコピーであり、値の一致は`cargo xtask conform`が見る。
static const float countedCoverageLowerBound = 0.0;

static const uint threadsPerSide = 16;
static const uint threadsPerGroup = threadsPerSide * threadsPerSide;

// 班ごとの数え上げ。全画素が直接1本のバッファへ原子的加算を積むと130個の位置へ競合が集中するため、
// 班の中で数えてから1回だけ足し込む。整数の数え上げであり、まとめる順で結果は変わらない。
groupshared uint groupHistogram[histogramSlotCount];

[shader("compute")]
[numthreads(threadsPerSide, threadsPerSide, 1)]
void computeMain(uint3 threadId : SV_DispatchThreadID, uint groupThreadIndex : SV_GroupIndex)
{
    for (uint slot = groupThreadIndex; slot < histogramSlotCount; slot += threadsPerGroup)
    {
        groupHistogram[slot] = 0;
    }
    GroupMemoryBarrierWithGroupSync();

    if (threadId.x < histogramExtent.width && threadId.y < histogramExtent.height)
    {
        float4 colorAndCoverage = hdrImage.Load(int3(int(threadId.x), int(threadId.y), 0));
        if (colorAndCoverage.a > countedCoverageLowerBound)
        {
            InterlockedAdd(groupHistogram[findHistogramSlot(binBoundaries, colorAndCoverage.rgb)], 1);
        }
    }
    GroupMemoryBarrierWithGroupSync();

    for (uint flushed = groupThreadIndex; flushed < histogramSlotCount; flushed += threadsPerGroup)
    {
        uint count = groupHistogram[flushed];
        if (count != 0)
        {
            InterlockedAdd(histogram[flushed], count);
        }
    }
}
