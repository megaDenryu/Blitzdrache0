// M7: 明るさの圧縮パス(判断38・39)。高ダイナミックレンジの中間画像(リニア)を全画面三角形でサンプリングし、
// 光のにじみ(1/2解像度)を加算合成してから露出乗算とACES近似で表示リニア0..1へ圧縮する。
// スワップチェーンはSRGB形式のため、sRGBへの符号化はハードウェアが行う。
// 背景の色で塗る視点では、高ダイナミックレンジの中間画像のアルファが覆いの割合であり、色は覆いの割合を掛けた値である。覆いの割合が0の画素は背景の色をそのまま出し、
// 0より大きい画素は色を覆いの割合で割り戻して圧縮し、残りの割合を背景の色で埋める。光のにじみは覆いの割合が0の画素には足さない。
// 空を描く視点は全画素が覆われているため混ぜず、今までと同じ式で圧縮する。
// 背景の色と混ぜるかは特殊化定数`blendWithBackgroundColor`で選び、空を描く変種と背景の色で塗る変種の2本のパイプラインを同じSPIR-Vから作る。混ぜない変種は分かれ道と背景の色の読み出しを畳む。
// 画素の混ぜ方と`acesFilmComponent`と`bloomStrength`とトーンカーブの5つの係数は`crates/blitz_engine/src/明るさの圧縮/画素の圧縮.rs`のコピーであり、演算の順をそれと一致させる。即時定数の並びの正本は`crates/blitz_render/src/vulkan/tonemap/明るさの圧縮の即時定数def.rs`、特殊化定数の番号の正本は`crates/blitz_render/src/vulkan/tonemap/空の描き方ごとのパイプラインdef.rs`である。
// 照合の表が守るのは表に載せた定数だけであり、画素段の式(割り戻しの順・覆いの割合0の分岐・トーンカーブの2つの形)は照合の対象にならない。コピーの式を変えても検査は落ちない。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」の背景の色の項
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import auto_exposure_state;

// 露出の決め方。`automatic`が0の場合は`exposure`がそのまま最終倍率であり、時刻別固定の補正段はCPUが畳み込み済みである。
// 1の場合は基準倍率へ「芸術的バイアス+GPU上の自動補正段」を2の冪として掛ける。自動補正段をCPUのプッシュ定数で
// 渡さないのは、そうすると同じフレームの集計が次のフレームの絵にしか効かず、1フレーム遅れになるためである。
// 背景の色を線形へ戻した3成分は、背景の色と混ぜる変種だけが読む。混ぜない変種へも同じ並びを積むのは、2本の変種が同じパイプラインレイアウトを共有し、記録の側が変種で即時定数の形を選び分けずに済むためである。
struct ExposurePush
{
    float exposure;
    float artisticBiasStep;
    uint automatic;
    float backgroundRed;
    float backgroundGreen;
    float backgroundBlue;
};

// 覆われていない画素を背景の色と混ぜるか。背景の色で塗る視点の変種だけが真を与える。
[vk::constant_id(0)]
const bool blendWithBackgroundColor = false;

[[vk::push_constant]]
ExposurePush exposurePush;

[[vk::binding(0, 0)]] Sampler2D hdrTexture;
[[vk::binding(1, 0)]] Sampler2D bloomTexture;
[[vk::binding(2, 0)]] StructuredBuffer<ExposureState> exposureState;

// そのフレームの最終露出倍率。
float finalExposure()
{
    if (exposurePush.automatic == 0)
    {
        return exposurePush.exposure;
    }
    float step = exposurePush.artisticBiasStep + automaticCompensationStep(exposureState[0]);
    return exposurePush.exposure * exp2(step);
}

struct VertexOutput
{
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

[shader("vertex")]
VertexOutput vertexMain(uint vertexID : SV_VertexID)
{
    // 全画面三角形: 頂点ID 0,1,2 をクリップ座標 (-1,-1),(3,-1),(-1,3) に写す。
    // VulkanのNDCはY下向きのため、uv=(0,0)が画面左上・テクスチャ先頭行と一致する。
    float2 corner = float2(float((vertexID << 1) & 2), float(vertexID & 2));
    VertexOutput output;
    output.position = float4(corner * 2.0 - 1.0, 0.0, 1.0);
    output.uv = corner;
    return output;
}

// ACESフィルミックトーンカーブの近似(Narkowiczの定数)`(a·x² + b·x) / (c·x² + d·x + e)`の5つの係数。
static const float acesNumeratorQuadratic = 2.51;
static const float acesNumeratorLinear = 0.03;
static const float acesDenominatorQuadratic = 2.43;
static const float acesDenominatorLinear = 0.59;
static const float acesDenominatorConstant = 0.14;

// 露出を掛けた0以上の線形の成分(無限大を含む)を0..1へ収める。1を超える値は分子と分母を値の2乗で割った形で求め、無限大どうしの割り算で非数を出さない。
float acesFilmComponent(float x)
{
    float compressed;
    if (x > 1.0)
    {
        float inverse = 1.0 / x;
        compressed = (acesNumeratorQuadratic + acesNumeratorLinear * inverse) / (acesDenominatorQuadratic + inverse * (acesDenominatorLinear + acesDenominatorConstant * inverse));
    }
    else
    {
        compressed = (x * (acesNumeratorQuadratic * x + acesNumeratorLinear)) / (x * (acesDenominatorQuadratic * x + acesDenominatorLinear) + acesDenominatorConstant);
    }
    return saturate(compressed);
}

float3 acesFilm(float3 x)
{
    return float3(acesFilmComponent(x.r), acesFilmComponent(x.g), acesFilmComponent(x.b));
}

// ピラミッド結果に掛ける合成強度(判断41)。拡大チェーンは段ごとに加算して値が積み上がるため
// 小さい係数で戻す。厳密なエネルギー保存(元からの減算)は行わず、ソフト閾値+小強度で過剰を避ける。
static const float bloomStrength = 0.06;

[shader("fragment")]
float4 fragmentMain(VertexOutput input) : SV_Target
{
    // 光のにじみは線形の高ダイナミックレンジの値のまま加算し、露出・トーンカーブは合成後の値に一度だけ効かせる(判断38の色の流れ)。露出は色と光のにじみのそれぞれへ掛けて足す。
    if (!blendWithBackgroundColor)
    {
        float exposure = finalExposure();
        float3 exposed = hdrTexture.Sample(input.uv).rgb * exposure + bloomTexture.Sample(input.uv).rgb * bloomStrength * exposure;
        return float4(acesFilm(exposed), 1.0);
    }
    float3 background = float3(exposurePush.backgroundRed, exposurePush.backgroundGreen, exposurePush.backgroundBlue);
    float4 covered = hdrTexture.Sample(input.uv);
    float coverage = covered.a;
    if (!(coverage > 0.0))
    {
        return float4(background, 1.0);
    }
    // 露出を掛けてから覆いの割合で割り戻す。割り戻しが無限大へ溢れた後に露出0を掛けて非数を出さないためである。
    float exposure = finalExposure();
    float3 exposedUnpremultiplied = covered.rgb * exposure / coverage + bloomTexture.Sample(input.uv).rgb * bloomStrength * exposure;
    float3 compressed = acesFilm(exposedUnpremultiplied);
    return float4(saturate(coverage * compressed + (1.0 - coverage) * background), 1.0);
}
