//! 共通表からコンパイル用の出力名と、公開静的値の宣言を作る。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`。

use super::{コンパイル結果のファイル名::コンパイル結果のファイル名, シェーダービルドエラー::シェーダービルドエラー, ビルドの出力先::ビルドの出力先};
use std::collections::BTreeMap;

pub(crate) struct 静的値の宣言の出力先 {
    出力先: ビルドの出力先,
}

impl 静的値の宣言の出力先 {
    pub(crate) fn 生成する(出力先: ビルドの出力先) -> Self {
        Self { 出力先 }
    }
}

macro_rules! 対応表から出力名と宣言を作る {
    ($(($出力名:ident, $モジュール:ident, $公開名:ident, $段の型:ident, $ファイル名:literal, $説明:literal)),* $(,)?) => {
        $(pub(super) const $出力名: コンパイル結果のファイル名 = コンパイル結果のファイル名::生成する($ファイル名);)*

        impl 静的値の宣言の出力先 {
            pub(crate) fn 静的値の宣言を書き出す(&self) -> Result<(), シェーダービルドエラー> {
                println!("cargo:rerun-if-changed=埋め込みシェーダーの対応表.rs");
                println!("cargo:rerun-if-changed=build.rs");
                println!("cargo:rerun-if-changed=build_support");
                let mut モジュールごとの宣言 = BTreeMap::<&str, String>::new();
                $(
                    モジュールごとの宣言.entry(stringify!($モジュール)).or_default().push_str(concat!(
                        "/// ", $説明, "\n",
                        "pub static ", stringify!($公開名), ": crate::", stringify!($段の型),
                        " = crate::", stringify!($段の型), "::埋め込みバイト列から生成する(",
                        "include_bytes!(concat!(env!(\"OUT_DIR\"), \"/", $ファイル名, "\")));\n",
                    ));
                )*
                for (モジュール名, 宣言) in モジュールごとの宣言 {
                    self.出力先.静的値の宣言を書き込む(モジュール名, 宣言)?;
                }
                Ok(())
            }
        }
    };
}

include!("../埋め込みシェーダーの対応表.rs");
埋め込みシェーダーの対応表!(対応表から出力名と宣言を作る);
