// 簡単な描き方の陰影。時刻・天空・照明の入力に依らない決まった光で、反射率と法線だけから色を決める。
// シーンと布の簡単な陰影の画素段が、この1つの式を共有する。照明問い合わせのセット(set3)を読まないのは、
// 簡単な描き方の視点ごとの描画資源が照明を問い合わせる資源を持たないためである。
// 参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

// 表面から決まった光へ向かう単位ベクトル。+Yが上であり、(0.4, 0.8, 0.6)を正規化した値である。斜め上から当て、真上の面と側面の明るさに差を付ける。
static const float3 simpleLightDirection = float3(0.3713907, 0.7427813, 0.5570860);
// 光の当たらない面にも残す明るさの割合。影を描かない描き方で、裏側の形も見分けられるようにする。
static const float simpleAmbientFactor = 0.35;
// 光に正対する面へ足す明るさの割合。環境の割合と足して1になり、反射率1の正対する面が1を超えない。
static const float simpleDirectFactor = 0.65;

// 反射率と法線から、決まった光で照らした色を返す。法線は単位長でなくてよい。
float3 simpleShade(float3 albedo, float3 normal)
{
    float facing = saturate(dot(normalize(normal), simpleLightDirection));
    return albedo * (simpleAmbientFactor + simpleDirectFactor * facing);
}
