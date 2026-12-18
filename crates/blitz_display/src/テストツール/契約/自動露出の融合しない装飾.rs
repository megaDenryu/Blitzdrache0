//! @explain @purpose @external @coupled 自動露出の単精度の加算と減算と乗算へ、最終SPIR-Vで融合しない装飾(NoContraction)が付いていることを検査する。
//!
//! 原文の`precise`修飾では足りないことが分かっているためこの検査を置く。slangc 2025.11の生成物には
//! `precise`が装飾を1つも残さず(`-fp-mode precise`でも同じ)、積和融合を許すかどうかがドライバー任せになる。
//! 融合が起きると境界のすぐ近くの画素が共有した境界の反対側のビンへ落ち、CPU正本とGPUのビンが1つずれる。
//! 装飾は`shaders/unfused_arithmetic.slang`のSPIR-Vインライン記述が付ける。
//!
//! 「全部の単精度の演算に付いていること」を条件にするのは、どの演算がCPU正本との一致契約に含まれるかを
//! 検査側がもう1つの台帳として持たないためである。自動露出の2つのコンピュートの浮動小数の演算はすべて正本のコピーである。
//! 数えるのは加算・減算・乗算の3命令だけである。除算は融合の対象にならないため数えない。

use blitz_shader_spirv::自動露出;

use super::シェーダーの装飾test準備::シェーダー中間表現の読み解き::{try_命令へ読み解く, 装飾の付いたidを集める};

const 融合しうる命令コード一覧: [u16; 3] = [129, 131, 133]; // 融合しうる単精度の演算の命令コード。SPIR-VのOpFAdd・OpFSub・OpFMulである。
const 装飾_NO_CONTRACTION: u32 = 42; // SPIR-Vの装飾NoContractionの値。

#[test]
fn 自動露出の単精度の加算と減算と乗算はすべて融合しない装飾が付く() {
    let 失敗: Vec<String> = [見本を検査する("集計", &自動露出::集計SPIRV), 見本を検査する("導出と適応", &自動露出::導出と適応SPIRV)].into_iter().flatten().collect();
    assert!(失敗.is_empty(), "{}", 失敗.join("\n"));
}

// @explain 1つの見本の加算・減算・乗算の結果へ装飾が付くかを検査する。付いていないものがあれば、見本の名前を付けた失敗の文を返す。
fn 見本を検査する(名前: &str, spirv: &blitz_shader_spirv::コンピュートシェーダーのSPIRV) -> Option<String> {
    let 命令一覧 = match try_命令へ読み解く(spirv.バイト列()) {
        Ok(一覧) => 一覧,
        Err(エラー) => return Some(format!("{名前}: SPIR-Vを読めない: {エラー}")),
    };
    // @external OpFAdd等の語は[結果の型, 結果のid, 被演算子...]の順に並ぶ。
    let 演算のid一覧: Vec<u32> = 命令一覧.iter().filter(|命令| 融合しうる命令コード一覧.contains(&命令.命令コード) && 命令.語一覧.len() >= 2).map(|命令| 命令.語一覧[1]).collect();
    if 演算のid一覧.is_empty() {
        return Some(format!("{名前}に単精度の加算と減算と乗算が1つも無い(コピーが消えている)"));
    }
    let 装飾済み = 装飾の付いたidを集める(&命令一覧, 装飾_NO_CONTRACTION);
    let 付いていない: Vec<u32> = 演算のid一覧.iter().copied().filter(|id| !装飾済み.contains(id)).collect();
    (!付いていない.is_empty()).then(|| format!("{名前}の単精度の演算{}件のうち{}件に融合しない装飾が付いていない(id{:?})", 演算のid一覧.len(), 付いていない.len(), 付いていない))
}
