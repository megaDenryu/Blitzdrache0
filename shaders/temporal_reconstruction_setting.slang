// 時間再構成のパスが押し込む即時定数と、そこから導く2つの規則(深度からビュー空間の奥行き・画素の中心の正規化装置座標)。
// 注意: 並びと値の意味は`crates/blitz_render/src/vulkan/時間再構成の資源def/setting.rs`の写しである。
// 押し込む側の並びが正本であり、片方だけを直すと値が1つずれたまま絵にしか出ない。
// 注意: 奥行きの復元の式は、透視投影では`crates/blitz_math/src/frame/透視投影の量def.rs`の、平行投影では
// `crates/blitz_math/src/frame/平行投影の量def.rs`の`奥行きを復元する`と同じである。
// 深度はどちらの映し方でもカメラの逆Z規約であり、1が近クリップ面、0が遠クリップ面である。
// 注意: 2つの規則の写しが`crates/blitz_render/src/vulkan/時間再構成の資源def/setting/即時定数test準備.rs`にある。式を直すときは写しも直す。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

struct TemporalReconstructionSetting
{
    float nearClip;
    float farClip;
    // 今のフレームの色が結果へ占める割合。正本は`crates/blitz_engine/src/時間再構成/constants.rs`。
    float currentFrameRatio;
    // 同じ面のものだと認める奥行きの食い違いの上限のうち、今のフレームの奥行きへ掛ける割合。
    // 上限は disocclusionDepthRatio * 今の奥行き + disocclusionLength である(正本は`blitz_engine`の`出現領域の許容`)。
    float disocclusionDepthRatio;
    uint2 extent;
    // 履歴が有効なら1。0のフレームは履歴を1画素も混ぜず、今のフレームの色をそのまま出す。
    // 判断cの「無効化した直後の1フレーム目は今のフレームの結果をそのまま出力する」を画素段で表す値である。
    uint historyValid;
    // 視点の映し方の番号。temporalPerspectiveProjectionかtemporalOrthographicProjectionであり、奥行きの戻し方だけを選ぶ。
    uint projectionKind;
    // 同じ面のものだと認める奥行きの食い違いの上限のうち、奥行きに依らないメートルの長さ。透視投影では0である。
    float disocclusionLength;
};

static const uint temporalPerspectiveProjection = 0;
static const uint temporalOrthographicProjection = 1;

// 深度が表すカメラからの奥行き。近クリップ面で近クリップ距離、遠クリップ面で遠クリップ距離になる。
// 平行投影の深度は奥行きに線形であり、透視投影の深度は奥行きの逆数に沿う。
float temporalViewDepthOfDepth(TemporalReconstructionSetting setting, float depth)
{
    if (setting.projectionKind == temporalOrthographicProjection)
    {
        return setting.farClip - depth * (setting.farClip - setting.nearClip);
    }
    return setting.farClip * setting.nearClip / (setting.nearClip + depth * (setting.farClip - setting.nearClip));
}

// 画素の中心が当たる正規化装置座標。横は右が正、縦は下が正である。
// 画素内ずらしを引かないのは、履歴画像の画素が「ずらしを均した後の像」を表すためである。動きベクトルは
// この画素に見えている点が1フレームで画面上を動いた量であり、静止したカメラでは零になる。零のとき履歴を
// 画素の中心そのものから読むことが、標本を積み上げた像を毎フレーム再標本化して鈍らせないための条件である。
float2 temporalPixelCenterNdc(uint2 extent, uint2 pixel)
{
    return float2(
        2.0 * (float(pixel.x) + 0.5) / float(extent.x) - 1.0,
        2.0 * (float(pixel.y) + 0.5) / float(extent.y) - 1.0);
}

// 正規化装置座標をテクスチャの参照位置へ写す。縦はどちらも下向きであるため符号を反転しない。
float2 temporalNdcToUv(float2 ndc)
{
    return ndc * 0.5 + 0.5;
}

// その点が画面の内側にあるか。内側なら真を返す向きで書くのは、非数が偽へ落ちて履歴を捨てる側へ回るためである。
// 「外側なら偽」の向きで書くと、非数の比較がすべて偽になって非数の画素が履歴を採る側へすり抜ける。
bool temporalInsideScreen(float2 ndc)
{
    return ndc.x >= -1.0 && ndc.x <= 1.0 && ndc.y >= -1.0 && ndc.y <= 1.0;
}

// 2つの奥行きが同じ面のものだと認められるか。割合を掛ける相手を今のフレームの側に採るのは、前のフレームの
// 奥行きが写し戻しの誤差を既に含んでおり、基準に据えると許容そのものが揺れるためである。
// 映し方を見ないのは、透視投影は長さが0の、平行投影は割合が0の上限としてCPUが1つの式へ揃えて渡すためである。
// これも「認められるなら真」の向きで書く。非数の奥行きは偽へ落ちて出現領域として捨てられる。
bool temporalSameSurface(TemporalReconstructionSetting setting, float previousViewDepth, float currentViewDepth)
{
    float difference = abs(previousViewDepth - currentViewDepth);
    return difference <= setting.disocclusionDepthRatio * currentViewDepth + setting.disocclusionLength;
}
