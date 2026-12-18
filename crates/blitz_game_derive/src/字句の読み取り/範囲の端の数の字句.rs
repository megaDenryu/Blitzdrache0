//! @explain @external @contract 範囲の端の数の字句: `#[範囲(下限 = 数, 上限 = 数)]` の数1つを読み、目録のクレートの `範囲の端の数` を作るトークン列にする工程。受け取るのは `=` の後ろの字句の列、返すのはトークン列である。
//! 長さと角度の端は、数の後ろに単位を付けて書く(`2メートル`・`90度`・`1.5ラジアン`)。番号の端は単位を付けない整数で書く。Rust の字句では、数の後ろに続けた名前は数の接尾辞として読まれるので、単位を接尾辞で読む。
//! 単位が欄の値の種類に合うかは欄の型が決めるので、ここでは見ず、目録を書き出すときに目録のクレートが検査する。単位の無い小数はどの種類の欄にも置けないので、ここでエラーにする。
//! 負の数は `-` と数の字句に分かれて来るので、`-` を先に読む。

use proc_macro2::{Literal, Span, TokenStream};
use quote::quote;
use syn::parse::ParseStream;
use syn::{Lit, Token};

// @explain @contract 符号と数の字句を読み、範囲の端の数を作るトークン列にする。単位の無い整数は i32 に、単位を付けた数は有限の f64 に収まらなければエラーを返す。
pub(crate) fn try_parse範囲の端の字句(入力: ParseStream) -> syn::Result<TokenStream> {
    let 負か = 入力.peek(Token![-]);
    if 負か {
        入力.parse::<Token![-]>()?;
    }
    let 符号 = if 負か { quote!(-) } else { quote!() };
    let (位置, 単位, 数) = match 入力.parse::<Lit>()? {
        Lit::Int(整数) if 整数.suffix().is_empty() => {
            let 絶対値: i64 = 整数.base10_parse()?;
            if i32::try_from(if 負か { -絶対値 } else { 絶対値 }).is_err() {
                return Err(syn::Error::new(整数.span(), "番号の範囲の端の整数が i32 に収まらない"));
            }
            return Ok(quote!(::blitz_game_catalog::範囲の端の数::単位の無い整数(#符号 #整数)));
        }
        Lit::Int(整数) => (整数.span(), 整数.suffix().to_owned(), 整数.base10_parse::<f64>()?),
        Lit::Float(小数) if 小数.suffix().is_empty() => {
            return Err(syn::Error::new(小数.span(), "範囲の端の小数には単位(メートル・度・ラジアン)を付ける。番号の欄の端は単位を付けない整数で書く"));
        }
        Lit::Float(小数) => (小数.span(), 小数.suffix().to_owned(), 小数.base10_parse::<f64>()?),
        ほかの字句 => {
            return Err(syn::Error::new_spanned(
                ほかの字句,
                "範囲の端には数を書く。長さと角度の端は単位を付け(2メートル・90度・1.5ラジアン)、番号の端は単位を付けない整数で書く",
            ));
        }
    };
    let 選択肢 = try_単位の選択肢(&単位, 位置)?;
    if !数.is_finite() {
        return Err(syn::Error::new(位置, "範囲の端の数が有限の f64 に収まらない"));
    }
    let mut 単位を外した数 = Literal::f64_unsuffixed(数);
    単位を外した数.set_span(位置);
    Ok(quote!(::blitz_game_catalog::範囲の端の数::#選択肢(#符号 #単位を外した数)))
}

// @explain 数に付けた単位を、範囲の端の数の選択肢の名前にする。未対応の単位なら、数の字句を指してエラーを返す。
fn try_単位の選択肢(単位: &str, 位置: Span) -> syn::Result<TokenStream> {
    match 単位 {
        "メートル" => Ok(quote!(メートル)),
        "度" => Ok(quote!(度)),
        "ラジアン" => Ok(quote!(ラジアン)),
        _ => Err(syn::Error::new(位置, format!("範囲の端の単位 {単位} は使えない。単位はメートル・度・ラジアンのどれかを書く"))),
    }
}
