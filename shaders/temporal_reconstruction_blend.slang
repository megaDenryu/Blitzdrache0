// 1画素ぶんの再構成の合成そのもの。受け取るのは今のフレームの色・履歴の色・近傍の色の範囲・履歴の採否・
// 今のフレームの寄与率、返すのは再構成後の色である。
// 注意: 合成の順の正本は`crates/blitz_engine/src/時間再構成/画素ごとの再構成.rs`であり、
// ここはそのコピーである。順は採否 → 近傍の範囲で収める → 輝度で重み付けて混ぜるの3段であり、入れ替えられない。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import unfused_arithmetic;

// 相対輝度Y = 0.2126R + 0.7152G + 0.0722B(BT.709の係数)の3成分の重み。
// 注意: 値の正本は`crates/blitz_engine/src/時間再構成/constants.rs`であり、その正本は
// 自動露出の層と同じ値でなければならない。3つの一致は`cargo xtask conform`の定数一致検査が見る。
static const float temporalRedWeight = 0.2126;
static const float temporalGreenWeight = 0.7152;
static const float temporalBlueWeight = 0.0722;

// 線形の色から相対輝度を求める。
// 注意: 3つの積を先に丸め、赤と緑の和を採ってから青を足す、この演算の順そのものがCPU正本との一致契約である。
// 積和融合を禁じるのは、融合すると混合の重みが正本と最下位の桁で食い違い、合成した入力の注入による
// 突き合わせの許容を誤差が食い潰すためである。禁止は`unfused_arithmetic`が生成物の水準で行う。
float temporalRelativeLuminance(float3 color)
{
    float weightedRed = unfusedMultiply(color.r, temporalRedWeight);
    float weightedGreen = unfusedMultiply(color.g, temporalGreenWeight);
    float weightedBlue = unfusedMultiply(color.b, temporalBlueWeight);
    return unfusedAdd(unfusedAdd(weightedRed, weightedGreen), weightedBlue);
}

// 履歴と今のフレームの色の輝度から決めた混合の重み。色の3成分と覆いの割合を同じ重みで混ぜるため、重みを値として持つ。
// 注意: CPU正本は`crates/blitz_engine/src/時間再構成/輝度で重み付けたブレンド.rs`の`輝度で決めた混合の重み`である。
struct TemporalBlendWeights
{
    float history;
    float current;
    float sum;
};

// 明るい側の寄与を下げる重み。両者の輝度が等しいとき、この重みで混ぜた値は指数移動平均と一致する。
// 注意: 重みを作る演算の順もCPU正本(`luminance_weighted_blend.rs`)のコピーである。
// 割り算は融合の対象にならないため、積と和だけを融合しない演算へ置き換える。
TemporalBlendWeights temporalLuminanceBlendWeights(float3 history, float3 current, float currentFrameRatio)
{
    TemporalBlendWeights weights;
    weights.history = unfusedSubtract(1.0, currentFrameRatio) / unfusedAdd(1.0, temporalRelativeLuminance(history));
    weights.current = currentFrameRatio / unfusedAdd(1.0, temporalRelativeLuminance(current));
    weights.sum = unfusedAdd(weights.history, weights.current);
    return weights;
}

// 成分1つぶんの重み付き平均。
float temporalMixComponent(float history, float current, TemporalBlendWeights weights)
{
    float weighted = unfusedAdd(unfusedMultiply(history, weights.history), unfusedMultiply(current, weights.current));
    return weighted / weights.sum;
}

// 明るい側の寄与を下げてから履歴と今のフレームを混ぜる。
float3 temporalLuminanceWeightedBlend(float3 history, float3 current, float currentFrameRatio)
{
    TemporalBlendWeights weights = temporalLuminanceBlendWeights(history, current, currentFrameRatio);
    return float3(
        temporalMixComponent(history.r, current.r, weights),
        temporalMixComponent(history.g, current.g, weights),
        temporalMixComponent(history.b, current.b, weights));
}

// 1画素ぶんの再構成。採否を最初に見るのは、捨てる画素で履歴の色も近傍の範囲も結果へ1つも関与させないためである。
// 混ぜてから捨てる形にすると、捨てた画素の結果が混合の丸め誤差の分だけ今のフレームの色から離れ、
// 履歴を無効化した直後の1フレーム目が今のフレームと一致するという判断cの規律が画素で破れる。
float3 temporalReconstructPixel(
    float3 currentColor,
    float3 historyColor,
    float3 neighborhoodMinimum,
    float3 neighborhoodMaximum,
    bool admitted,
    float currentFrameRatio)
{
    if (!admitted)
    {
        return currentColor;
    }
    float3 clampedHistory = clamp(historyColor, neighborhoodMinimum, neighborhoodMaximum);
    return temporalLuminanceWeightedBlend(clampedHistory, currentColor, currentFrameRatio);
}

// 1画素ぶんの覆いの割合の再構成。色と同じ採否に従い、近傍の覆いの割合の範囲で収め、色と同じ重みで混ぜる。
// 同じ重みで混ぜるのは、色が覆いの割合を掛けた値であり、混ぜた色を混ぜた覆いの割合で割り戻した値を混ぜる前の2つの色の間に入れるためである。
// 注意: 合成の順の正本は`crates/blitz_engine/src/時間再構成/覆いの割合を持つ色の再構成.rs`であり、ここはそのコピーである。
// 重みは収めた履歴の色と今のフレームの色から求める。`temporalReconstructPixel`が色を混ぜる重みと同じ値である。
float temporalReconstructCoverage(
    float currentCoverage,
    float historyCoverage,
    float neighborhoodMinimum,
    float neighborhoodMaximum,
    float3 clampedHistoryColor,
    float3 currentColor,
    bool admitted,
    float currentFrameRatio)
{
    if (!admitted)
    {
        return currentCoverage;
    }
    float clampedHistory = clamp(historyCoverage, neighborhoodMinimum, neighborhoodMaximum);
    TemporalBlendWeights weights = temporalLuminanceBlendWeights(clampedHistoryColor, currentColor, currentFrameRatio);
    return temporalMixComponent(clampedHistory, currentCoverage, weights);
}
