// 時間再構成のパスの2つの変種が共有する、全画面三角形の頂点段と、今のフレームの色を履歴と混ぜるところまでの1画素ぶんの計算。
// 覆いの割合つきの変種(`temporal_reconstruction.slang`)と色と奥行きだけの変種(`temporal_reconstruction_color_and_depth.slang`)は、
// 添付の枚数と束縛の数が違うため別のモジュールに分ける。2つが共有する4つの束縛と即時定数はここで宣言し、
// 履歴の覆いの割合の束縛(4番)は覆いの割合つきの変種だけが宣言する。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.7 ゲームの視点がエディターだけの処理の計算コストを払わない形(性能の要求2)」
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

// 今のフレームの色を履歴と混ぜたところまでの1画素ぶんの結果。覆いの割合つきの変種は、これに続けて覆いの割合を混ぜる。
struct TemporalColorReconstruction
{
    float4 currentSample;       // 今のフレームの色。第4成分は覆いの割合である
    float currentViewDepth;     // 今のフレームのビュー空間の奥行き。履歴の第4成分へ載せる
    float2 historyUv;           // 前のフレームの位置へ写し戻した標本の位置
    bool admitted;              // 履歴を採るか
    float4 neighborhoodMinimum; // 近傍の成分ごとの最小
    float4 neighborhoodMaximum; // 近傍の成分ごとの最大
    float3 clampedHistoryColor; // 近傍の範囲で収めた履歴の色
    float3 resolved;            // 再構成後の色
};

TemporalColorReconstruction temporalReconstructColor(uint2 pixel)
{
    int3 loadPosition = int3(int(pixel.x), int(pixel.y), 0);
    TemporalColorReconstruction result;
    result.currentSample = currentColorImage.Load(loadPosition);
    float3 currentColor = result.currentSample.rgb;
    result.currentViewDepth = temporalViewDepthOfDepth(temporalSetting, depthImage.Load(loadPosition));

    float2 motion = motionVectorImage.Load(loadPosition);
    float2 previousNdc = temporalPixelCenterNdc(temporalSetting.extent, pixel) + motion;
    result.historyUv = temporalNdcToUv(previousNdc);
    float4 history = historyImage.SampleLevel(result.historyUv, 0.0);
    result.admitted = temporalSetting.historyValid != 0
        && temporalInsideScreen(previousNdc)
        && temporalSameSurface(temporalSetting, history.a, result.currentViewDepth);

    neighborhoodRange(pixel, result.neighborhoodMinimum, result.neighborhoodMaximum);
    result.resolved = temporalReconstructPixel(
        currentColor, history.rgb, result.neighborhoodMinimum.rgb, result.neighborhoodMaximum.rgb, result.admitted, temporalSetting.currentFrameRatio);
    result.clampedHistoryColor = clamp(history.rgb, result.neighborhoodMinimum.rgb, result.neighborhoodMaximum.rgb);
    return result;
}
