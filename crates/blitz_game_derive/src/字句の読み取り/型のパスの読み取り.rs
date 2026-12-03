//! 型のパスの読み取り: 欄の型の字句を、型の名前の最後の段で読む工程。受け取るのは欄の型と名前、返すのはその段の型の引数である。ゲームの物の型の欄の種類の見分けが使う。
//! 手続きマクロは型の中身を知れないので、名前だけで読む。マクロの展開が包んだ見えない括弧と、書いた丸括弧は外してから読む。

use syn::{GenericArgument, PathArguments, Type, TypePath};

// 型の名前の最後の段が名前と同じなら、その段の型の引数(ちょうど1つでなければ断る)。同じでなければ無い。
pub(crate) fn try_find型の引数<'a>(型: &'a Type, 名前: &str) -> syn::Result<Option<&'a Type>> {
    let Type::Path(TypePath { qself: None, path, .. }) = 括弧を外した型(型) else { return Ok(None) };
    let Some(最後の段) = path.segments.last() else { return Ok(None) };
    if 最後の段.ident != 名前 {
        return Ok(None);
    }
    let 引数をちょうど1つ書いていない = || syn::Error::new_spanned(最後の段, format!("{名前} には型の引数をちょうど1つ書く"));
    let PathArguments::AngleBracketed(引数) = &最後の段.arguments else {
        return Err(引数をちょうど1つ書いていない());
    };
    match (引数.args.len(), 引数.args.first()) {
        (1, Some(GenericArgument::Type(引数の型))) => Ok(Some(引数の型)),
        _ => Err(引数をちょうど1つ書いていない()),
    }
}

// マクロの展開が包んだ見えない括弧と、書いた丸括弧を外した型。
pub(crate) fn 括弧を外した型(型: &Type) -> &Type {
    match 型 {
        Type::Group(包んだ型) => 括弧を外した型(&包んだ型.elem),
        Type::Paren(包んだ型) => 括弧を外した型(&包んだ型.elem),
        ほかの型 => ほかの型,
    }
}
