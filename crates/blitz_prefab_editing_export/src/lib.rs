//! @contract インスタンスの展開と動く部分木の根の割り出しはプレハブのコアの出現の木を使い、このクレートで割り出し直さない。
//! @contract このクレートは画面、egui、描画、ゲームのコードを知らず、ファイルを書かない。実行用のプレハブを組む関数と骨格のファイルのベイクはどちらも値を返し、バイト列はエンジンの書き出しの関数が作る。
//! @coupled 関節の列(関節の順)は、プレハブの書き出しの骨格への参照とベイクのどちらも、コアの `モデルの骨格::iter関節` の1か所から作る。
//! @coupled 世界の書き出し(`blitz_chunk_editing_export`)が、プロジェクトのプレハブとチャンクの中身を `try_実行用のプレハブを組む` で組む。骨格のファイルのベイクには、まだ製品の呼び手が無い。
//! @see `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` の契約4・契約5、`_doc/設計/プレハブのインスタンスの書き出しの実装の設計.md` の決め1・決め5〜決め8と契約3、`_doc/設計/骨格のファイルのベイクとエディターとの一致の実装の設計.md` の判断D2。

#![forbid(unsafe_code)]

#[path = "どこにも無い骨を指す重みの数def.rs"]
mod どこにも無い骨を指す重みの数def;
#[path = "まとめるメッシュdef.rs"]
mod まとめるメッシュdef;
#[path = "まとめ方の閾値def.rs"]
mod まとめ方の閾値def;
#[path = "スキンの形の重みの表def.rs"]
mod スキンの形の重みの表def;
#[path = "プレハブの書き出しerror.rs"]
mod プレハブの書き出しerror;
#[path = "元のゲームオブジェクトへの経路の計算.rs"]
mod 元のゲームオブジェクトへの経路の計算;
#[path = "出現の配置.rs"]
mod 出現の配置;
#[path = "基本色の画像の格納.rs"]
mod 基本色の画像の格納;
#[path = "実行用のプレハブの書き出し結果def.rs"]
mod 実行用のプレハブの書き出し結果def;
#[path = "実行用のプレハブを組む.rs"]
mod 実行用のプレハブを組む;
#[path = "展開した参照先def.rs"]
mod 展開した参照先def;
#[path = "形の分類.rs"]
mod 形の分類;
#[path = "形の描き方def.rs"]
mod 形の描き方def;
#[path = "形の材料def.rs"]
mod 形の材料def;
#[path = "形の配置def.rs"]
mod 形の配置def;
#[path = "形の鍵def.rs"]
mod 形の鍵def;
#[path = "描く物の組み立て.rs"]
mod 描く物の組み立て;
#[path = "書き出しの参照先の表def.rs"]
mod 書き出しの参照先の表def;
#[path = "材質の表を組む.rs"]
mod 材質の表を組む;
#[path = "材質の鍵def.rs"]
mod 材質の鍵def;
#[path = "根の描き方def.rs"]
mod 根の描き方def;
#[path = "根の配置def.rs"]
mod 根の配置def;
#[path = "止まった所の無い木にする.rs"]
mod 止まった所の無い木にする;
#[path = "画像の鍵def.rs"]
mod 画像の鍵def;
#[path = "組み立て中のテクスチャの表def.rs"]
mod 組み立て中のテクスチャの表def;
#[path = "組み立て中のメッシュの表def.rs"]
mod 組み立て中のメッシュの表def;
#[path = "置き方の計画def.rs"]
mod 置き方の計画def;
#[path = "計画の根def.rs"]
mod 計画の根def;
#[path = "骨格のファイルのベイク.rs"]
mod 骨格のファイルのベイク;
#[path = "骨格のファイルのベイクerror.rs"]
mod 骨格のファイルのベイクerror;
#[path = "骨格への参照を作る.rs"]
mod 骨格への参照を作る;

pub use どこにも無い骨を指す重みの数def::どこにも無い骨を指す重みの数;
pub use まとめ方の閾値def::{まとめ方の閾値, 出力頂点数, 同じ形の配置数};
pub use プレハブの書き出しerror::プレハブの書き出しError;
pub use 実行用のプレハブの書き出し結果def::実行用のプレハブの書き出し結果;
pub use 実行用のプレハブを組む::try_実行用のプレハブを組む;
pub use 形の鍵def::形の鍵;
pub use 書き出しの参照先の表def::書き出しの参照先の表;
pub use 置き方の計画def::置き方の計画Error;
pub use 骨格のファイルのベイク::try_骨格のファイルをベイクする;
pub use 骨格のファイルのベイクerror::骨格のファイルのベイクError;
