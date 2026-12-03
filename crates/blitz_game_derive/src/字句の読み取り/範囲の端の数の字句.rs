//! 範囲の端の数の字句: `#[範囲(下限 = 数, 上限 = 数)]` の数1つを読み、目録のクレートの `範囲の端の数` を作るトークン列にする工程。受け取るのは `=` の後ろの字句の流れ、返すのはトークン列である。
//! 整数で書けば整数、小数で書けば実数にする。どの種類の欄へ置けるかは欄の型が決めるので、ここでは見ず、目録を書き出すときに目録のクレートが確かめる。
//! 負の数は `-` と数の字句に分かれて来るので、`-` を先に読む。接尾辞(`1u8` など)は、欄の種類と食い違うので断る。

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::ParseStream;
use syn::{Lit, Token};

// 符号と数の字句を読み、範囲の端の数を作るトークン列にする。整数は i32 に、小数は有限の f64 に収まらなければ断る。
pub(crate) fn try_parse範囲の端の数(入力: ParseStream) -> syn::Result<TokenStream> {
    let 負か = 入力.peek(Token![-]);
    if 負か {
        入力.parse::<Token![-]>()?;
    }
    let 符号 = if 負か { quote!(-) } else { quote!() };
    match 入力.parse::<Lit>()? {
        Lit::Int(整数) => {
            check接尾辞が無い(整数.suffix(), &整数)?;
            let 絶対値: i64 = 整数.base10_parse()?;
            let 値 = if 負か { -絶対値 } else { 絶対値 };
            if i32::try_from(値).is_err() {
                return Err(syn::Error::new(整数.span(), "範囲の端の整数が i32 に収まらない"));
            }
            Ok(quote!(::blitz_game_catalog::範囲の端の数::整数(#符号 #整数)))
        }
        Lit::Float(小数) => {
            check接尾辞が無い(小数.suffix(), &小数)?;
            if !小数.base10_parse::<f64>()?.is_finite() {
                return Err(syn::Error::new(小数.span(), "範囲の端の小数が有限の f64 に収まらない"));
            }
            Ok(quote!(::blitz_game_catalog::範囲の端の数::実数(#符号 #小数)))
        }
        ほかの字句 => Err(syn::Error::new_spanned(ほかの字句, "範囲の端には整数か小数を書く")),
    }
}

// 数の字句が接尾辞を持たないことを確かめる。
fn check接尾辞が無い(接尾辞: &str, 字句: &impl quote::ToTokens) -> syn::Result<()> {
    if 接尾辞.is_empty() {
        return Ok(());
    }
    Err(syn::Error::new_spanned(字句, "範囲の端の数に接尾辞を付けない。欄の種類は欄の型が決める"))
}
