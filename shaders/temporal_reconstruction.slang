// 時間再構成のパス。動きベクトルで写した前のフレームの色を今のフレームの色へ混ぜ、結果を3枚へ書く。
// 第0の添付は高ダイナミックレンジの中間画像であり、以後の光のにじみ・自動露出の集計・明るさの圧縮がこの結果を読む。
// 第1の添付は履歴画像の書き込み側であり、第4成分へ今のフレームのビュー空間の奥行きを載せて次のフレームの
// 棄却の照合に使う(追加の資源を持たないため。参照: `_doc/設計/時間再構成.md`「判断f: 純関数層の中身」)。
// 第2の添付は履歴の覆いの割合の書き込み側である。第0の添付の第4成分へ書く再構成後の覆いの割合を、次のフレームが読む履歴として残す。
// 覆いの割合は色と同じく近傍の範囲で収め、色と同じ重みで履歴と混ぜる(`temporalReconstructCoverage`)。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」の背景の色の項
//
// 今のフレームの色を整数の位置で読み出すのは、履歴を無効化した直後の1フレーム目の結果が今のフレームの色と
// 画素の値まで一致しなければならないためである。標本器を通すと補間の丸めがこの一致を壊しうる。
// 履歴だけは写し戻した位置が画素の中心から外れるため、線形補間の標本器で読む。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import temporal_reconstruction_blend;
import temporal_reconstruction_setting;

[[vk::binding(0, 0)]] Texture2D<float4> currentColorImage;
[[vk::binding(1, 0)]] Sampler2D historyImage;
[[vk::binding(2, 0)]] Texture2D<float2> motionVectorImage;
[[vk::binding(3, 0)]] Texture2D<float> depthImage;
[[vk::binding(4, 0)]] Sampler2D<float> historyCoverageImage;
[[vk::push_constant]] TemporalReconstructionSetting temporalSetting;

struct VertexOutput
{
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

[shader("vertex")]
VertexOutput vertexMain(uint vertexID : SV_VertexID)
{
    // 全画面三角形(tonemap.slangと同じcorner写像)。
    float2 corner = float2(float((vertexID << 1) & 2), float(vertexID & 2));
    VertexOutput output;
    output.position = float4(corner * 2.0 - 1.0, 0.0, 1.0);
    output.uv = corner;
    return output;
}

struct ReconstructionOutput
{
    float4 resolvedColor : SV_Target0;
    float4 historyRecord : SV_Target1;
    float historyCoverage : SV_Target2;
};

// その画素を中心とする3x3の近傍が成分ごとに取る最小と最大。第4成分は覆いの割合の最小と最大である。範囲の外へはみ出す位置は端の画素へ張り付ける。
// 張り付けるのは、画面の縁で近傍の件数が減ると範囲が狭まり、縁だけ履歴の寄与が落ちるためである。
void neighborhoodRange(uint2 pixel, out float4 minimum, out float4 maximum)
{
    uint2 extent = temporalSetting.extent;
    float4 center = currentColorImage.Load(int3(int(pixel.x), int(pixel.y), 0));
    minimum = center;
    maximum = center;
    for (int down = -1; down <= 1; ++down)
    {
        for (int right = -1; right <= 1; ++right)
        {
            int2 position = int2(
                clamp(int(pixel.x) + right, 0, int(extent.x) - 1),
                clamp(int(pixel.y) + down, 0, int(extent.y) - 1));
            float4 neighbor = currentColorImage.Load(int3(position, 0));
            minimum = min(minimum, neighbor);
            maximum = max(maximum, neighbor);
        }
    }
}

[shader("fragment")]
ReconstructionOutput fragmentMain(VertexOutput input)
{
    uint2 pixel = uint2(input.position.xy);
    int3 loadPosition = int3(int(pixel.x), int(pixel.y), 0);
    float4 currentSample = currentColorImage.Load(loadPosition);
    float3 currentColor = currentSample.rgb;
    float currentViewDepth = temporalViewDepthOfDepth(temporalSetting, depthImage.Load(loadPosition));

    float2 motion = motionVectorImage.Load(loadPosition);
    float2 previousNdc = temporalPixelCenterNdc(temporalSetting.extent, pixel) + motion;
    float2 historyUv = temporalNdcToUv(previousNdc);
    float4 history = historyImage.SampleLevel(historyUv, 0.0);
    bool admitted = temporalSetting.historyValid != 0
        && temporalInsideScreen(previousNdc)
        && temporalSameSurface(temporalSetting, history.a, currentViewDepth);

    float4 neighborhoodMinimum;
    float4 neighborhoodMaximum;
    neighborhoodRange(pixel, neighborhoodMinimum, neighborhoodMaximum);
    float3 resolved = temporalReconstructPixel(
        currentColor, history.rgb, neighborhoodMinimum.rgb, neighborhoodMaximum.rgb, admitted, temporalSetting.currentFrameRatio);
    float3 clampedHistoryColor = clamp(history.rgb, neighborhoodMinimum.rgb, neighborhoodMaximum.rgb);
    float historyCoverage = historyCoverageImage.SampleLevel(historyUv, 0.0);
    float resolvedCoverage = temporalReconstructCoverage(
        currentSample.a, historyCoverage, neighborhoodMinimum.a, neighborhoodMaximum.a, clampedHistoryColor, currentColor, admitted, temporalSetting.currentFrameRatio);

    ReconstructionOutput output;
    output.resolvedColor = float4(resolved, resolvedCoverage);
    output.historyRecord = float4(resolved, currentViewDepth);
    output.historyCoverage = resolvedCoverage;
    return output;
}
