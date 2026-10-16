// 時間再構成のパスの覆いの割合つきの変種。動きベクトルで写した前のフレームの色と覆いの割合を今のフレームへ混ぜ、結果を3枚へ書く。
// 背景の色で塗る視点を受け取る視点ごとの描画資源(エディターの視点)が使う。色を混ぜるところまでは色と奥行きだけの変種と同じ計算であり、`temporal_reconstruction_frame.slang`が持つ。
// 第0の添付は高ダイナミックレンジの中間画像であり、以後の光のにじみ・自動露出の集計・明るさの圧縮がこの結果を読む。第4成分へ再構成後の覆いの割合を書く。
// 第1の添付は履歴画像の書き込み側であり、第4成分へ今のフレームのビュー空間の奥行きを載せて次のフレームの
// 棄却の照合に使う(追加の資源を持たないため。参照: `_doc/設計/時間再構成.md`「判断f: 純関数層の中身」)。
// 第2の添付は履歴の覆いの割合の書き込み側である。第0の添付の第4成分へ書く再構成後の覆いの割合を、次のフレームが読む履歴として残す。
// 覆いの割合は色と同じく近傍の範囲で収め、色と同じ重みで履歴と混ぜる(`temporalReconstructCoverage`)。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」の背景の色の項
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import temporal_reconstruction_blend;
import temporal_reconstruction_frame;
import temporal_reconstruction_setting;

[[vk::binding(4, 0)]] Sampler2D<float> historyCoverageImage;

struct ReconstructionOutput
{
    float4 resolvedColor : SV_Target0;
    float4 historyRecord : SV_Target1;
    float historyCoverage : SV_Target2;
};

[shader("fragment")]
ReconstructionOutput fragmentMain(VertexOutput input)
{
    TemporalColorReconstruction color = temporalReconstructColor(uint2(input.position.xy));
    float historyCoverage = historyCoverageImage.SampleLevel(color.historyUv, 0.0);
    float resolvedCoverage = temporalReconstructCoverage(
        color.currentSample.a,
        historyCoverage,
        color.neighborhoodMinimum.a,
        color.neighborhoodMaximum.a,
        color.clampedHistoryColor,
        color.currentSample.rgb,
        color.admitted,
        temporalSetting.currentFrameRatio);

    ReconstructionOutput output;
    output.resolvedColor = float4(color.resolved, resolvedCoverage);
    output.historyRecord = float4(color.resolved, color.currentViewDepth);
    output.historyCoverage = resolvedCoverage;
    return output;
}
