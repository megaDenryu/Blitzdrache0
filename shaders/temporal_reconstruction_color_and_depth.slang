// 時間再構成のパスの色と奥行きだけの変種。動きベクトルで写した前のフレームの色を今のフレームの色へ混ぜ、結果を2枚へ書く。覆いの割合の履歴を読まず書かない。
// 背景の色で塗る視点を受け取らない視点ごとの描画資源(ゲームの視点)が使う。色を混ぜる計算は覆いの割合つきの変種と同じであり、`temporal_reconstruction_frame.slang`が持つ。
// 第0の添付は高ダイナミックレンジの中間画像であり、第4成分へ1を書く。今のフレームの色へ書くパス(シーン・粒子・空)とクリア色の α がどれも1であるためである。
// 第4成分を読むのは自動露出の集計だけであり(覆いの割合が下限を超える画素を数える)、1はどの画素も数える値である。光のにじみと、空を描く変種の明るさの圧縮は第4成分を読まない。
// 第1の添付は履歴画像の書き込み側であり、覆いの割合つきの変種と同じく第4成分へ今のフレームのビュー空間の奥行きを載せる。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.7 ゲームの視点がエディターだけの処理の計算コストを払わない形(性能の要求2)」
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import temporal_reconstruction_frame;

// 第0の添付の第4成分へ書く値。今のフレームの色へ書くパスとクリア色の α がどれも1であるため、どの画素もこの値になる。
static const float coveredEverywhere = 1.0;

struct ColorAndDepthReconstructionOutput
{
    float4 resolvedColor : SV_Target0;
    float4 historyRecord : SV_Target1;
};

[shader("fragment")]
ColorAndDepthReconstructionOutput fragmentMain(VertexOutput input)
{
    TemporalColorReconstruction color = temporalReconstructColor(uint2(input.position.xy));
    ColorAndDepthReconstructionOutput output;
    output.resolvedColor = float4(color.resolved, coveredEverywhere);
    output.historyRecord = float4(color.resolved, color.currentViewDepth);
    return output;
}
