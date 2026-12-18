//! @explain @contract @see エディター基盤のコア(ネイティブ版エディターの層3)。エディター基盤のコアとは、編集ファイルを開いて閉じて保存し、操作コマンドを適用・取り消し・やり直しして、
//! その履歴と保存済みかどうかを持つ層のことである。
//!
//! この層は画面にも、ゲームドメインにも、道具の資源の形にも依存しない。道具のコア(層5)は自分の編集ファイルの型へ `編集できるファイル` と `保存できるファイル` を実装し、
//! コマンド・確認済みの書き換え・取り消しの材料・変更の範囲の型を自分で決める。取り消しは、コマンドが適用のときに返した取り消しの材料で戻し、
//! やり直しは同じコマンドを確認してから適用し直す(2026-10-05 オーナー裁定)。
//!
//! 使い方: 開いている編集ファイルを入れる入れ物(ネイティブのファイルの開閉と、開いているファイルの管理)が `開いている編集ファイルの識別子の発行元` を1つずつ持ち、道具のコアのファイルを `開いている編集ファイル::新しいファイルを開く` か `開いている編集ファイル::try_保存先から開く` で
//! その発行元を渡して開き、`try_applyコマンド`・`取り消す`・`やり直す`・`try_保存する` を呼ぶ。開いている編集ファイルは開くたびに新しい識別子を持つ。
//! 適用・取り消し・やり直しは、道具の語彙の変更の範囲を返す。画面はその範囲だけを描き直す。外の書き換えの読み直しの項目を取り消すかやり直したときだけ、範囲でなく中身を丸ごと入れ替えたことを返す(`取り消しとやり直しの変化Kind`)。適用・取り消し・やり直しが内容を変えるたびに、開いている編集ファイルは `編集ファイルの更新番号` を1つ進める。
//!
//! 種類の違う開いているファイル(物語編集・仕様編集・タイムラインなど)は、`開いているファイルの管理` が型を消して1つに持つ。道具のコアは自分の編集ファイルの型へ `ファイルの種類` を実装して登録簿へ登録し、閉じるときの確認・保存・取り消し・自動保存は `型を消したファイル` の同じ経路を通る(参照: `_doc/設計/演出のタイムラインの実装の設計.md`「判断8」)。
//!
//! 注意: このクレートは ash・blitz_render・egui・egui-winit・winit・sengen_egui に、推移的にも依存しない。serde も持たない。
//! 直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断17」。

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "アセットの参照の表def.rs"]
mod アセットの参照の表def;
#[path = "アセットの要約def.rs"]
mod アセットの要約def;
#[path = "アセットの要約の表def.rs"]
mod アセットの要約の表def;
#[path = "アセットの識別子def.rs"]
mod アセットの識別子def;
#[path = "アセットの識別子で開くerror.rs"]
mod アセットの識別子で開くerror;
#[path = "アセットの識別子で開く窓口def.rs"]
mod アセットの識別子で開く窓口def;
#[path = "描画アセットの控えdef.rs"]
mod 描画アセットの控えdef;

#[path = "アセットの識別子と参照先def.rs"]
mod アセットの識別子と参照先def;
#[path = "アセットの識別子の表def.rs"]
mod アセットの識別子の表def;
#[path = "インスペクターの欄def.rs"]
mod インスペクターの欄def;
#[path = "エディターでの使用状況def.rs"]
mod エディターでの使用状況def;
#[path = "エディターでの使用状況の判定error.rs"]
mod エディターでの使用状況の判定error;
#[path = "エディターの利用者ごとの設定のパスの宣言.rs"]
mod エディターの利用者ごとの設定のパスの宣言;
#[path = "コマンドの列をファイルへ適用する工程.rs"]
mod コマンドの列をファイルへ適用する工程;
#[path = "ファイルと使い回す符号化結果def.rs"]
mod ファイルと使い回す符号化結果def;
#[path = "ファイルと操作の履歴def.rs"]
mod ファイルと操作の履歴def;
#[path = "ファイルの位置の種類kind.rs"]
mod ファイルの位置の種類kind;
#[path = "ファイルの保存先の変換error.rs"]
mod ファイルの保存先の変換error;
#[path = "ファイルの名前を付けて保存error.rs"]
mod ファイルの名前を付けて保存error;
#[path = "ファイルの拡張子def.rs"]
mod ファイルの拡張子def;
#[path = "ファイルの書き手def.rs"]
mod ファイルの書き手def;
#[path = "ファイルの種類def.rs"]
mod ファイルの種類def;
#[path = "ファイルの種類の名前def.rs"]
mod ファイルの種類の名前def;
#[path = "ファイルの種類の登録簿def.rs"]
mod ファイルの種類の登録簿def;
#[path = "ファイルの追加error.rs"]
mod ファイルの追加error;
#[path = "ファイルを閉じたかresult.rs"]
mod ファイルを閉じたかresult;
#[path = "ファイルを開く係def.rs"]
mod ファイルを開く係def;
#[path = "ファイル格納先def.rs"]
mod ファイル格納先def;
#[path = "プロジェクトの中身def.rs"]
mod プロジェクトの中身def;
#[path = "プロジェクトの中身のファイルdef.rs"]
mod プロジェクトの中身のファイルdef;
#[path = "プロジェクトの名前def.rs"]
mod プロジェクトの名前def;
#[path = "プロジェクトの置き先def.rs"]
mod プロジェクトの置き先def;
#[path = "プロジェクトの見分けdef.rs"]
mod プロジェクトの見分けdef;
#[path = "プロジェクトの識別子def.rs"]
mod プロジェクトの識別子def;
#[path = "プロジェクトフォルダーdef.rs"]
mod プロジェクトフォルダーdef;
#[path = "プロジェクトフォルダーからの相対パスdef.rs"]
mod プロジェクトフォルダーからの相対パスdef;
#[path = "プロジェクトフォルダーの下の保存先def.rs"]
mod プロジェクトフォルダーの下の保存先def;
#[path = "プロジェクトフォルダーの中のファイルの位置def.rs"]
mod プロジェクトフォルダーの中のファイルの位置def;
#[path = "プロジェクトフォルダーの中のフォルダーの位置def.rs"]
mod プロジェクトフォルダーの中のフォルダーの位置def;
#[path = "プロジェクトフォルダーの実体def.rs"]
mod プロジェクトフォルダーの実体def;
#[path = "プロジェクトフォルダーの直下の項目def.rs"]
mod プロジェクトフォルダーの直下の項目def;
#[path = "プロジェクトフォルダーをたどった結果def.rs"]
mod プロジェクトフォルダーをたどった結果def;
#[path = "リリースバージョンの番号def.rs"]
mod リリースバージョンの番号def;
#[path = "ログに書く操作def.rs"]
mod ログに書く操作def;
#[path = "中身のハッシュdef.rs"]
mod 中身のハッシュdef;
#[path = "乱数の128ビット値def.rs"]
mod 乱数の128ビット値def;
#[path = "使用中のプロジェクトフォルダーdef.rs"]
mod 使用中のプロジェクトフォルダーdef;
#[path = "使用中のプロジェクトフォルダーの生成error.rs"]
mod 使用中のプロジェクトフォルダーの生成error;
#[path = "保存した時点def.rs"]
mod 保存した時点def;
#[path = "保存できるファイルdef.rs"]
mod 保存できるファイルdef;
#[path = "保存の内容def.rs"]
mod 保存の内容def;
#[path = "保存の内容の形def.rs"]
mod 保存の内容の形def;
#[path = "保存の形のバージョンdef.rs"]
mod 保存の形のバージョンdef;
#[path = "保存の形のバージョンの確認error.rs"]
mod 保存の形のバージョンの確認error;
#[path = "保存の材料def.rs"]
mod 保存の材料def;
#[path = "保存先def.rs"]
mod 保存先def;
#[path = "保存先から読んだファイルdef.rs"]
mod 保存先から読んだファイルdef;
#[path = "保存先と保存した時点def.rs"]
mod 保存先と保存した時点def;
#[path = "保存先にあるファイルの扱いdef.rs"]
mod 保存先にあるファイルの扱いdef;
#[path = "保存先の今の様子def.rs"]
mod 保存先の今の様子def;
#[path = "保存先の入出力error.rs"]
mod 保存先の入出力error;
#[path = "保存先の書き換えerror.rs"]
mod 保存先の書き換えerror;
#[path = "保存先の様子の観測def.rs"]
mod 保存先の様子の観測def;
#[path = "保存先の観測の番号def.rs"]
mod 保存先の観測の番号def;
#[path = "先頭データと塊の列def.rs"]
mod 先頭データと塊の列def;
#[path = "先頭データのアセットの識別子error.rs"]
mod 先頭データのアセットの識別子error;
#[path = "入出力の向きdef.rs"]
mod 入出力の向きdef;
#[path = "共有する符号化結果def.rs"]
mod 共有する符号化結果def;
#[path = "再生中の世界の見せ方def.rs"]
mod 再生中の世界の見せ方def;
#[path = "再生中の世界への書き込みdef.rs"]
mod 再生中の世界への書き込みdef;
#[path = "再生中の欄の名前def.rs"]
mod 再生中の欄の名前def;
#[path = "再生中の欄の識別子def.rs"]
mod 再生中の欄の識別子def;
#[path = "再生中の物def.rs"]
mod 再生中の物def;
#[path = "再生中の物の名前def.rs"]
mod 再生中の物の名前def;
#[path = "利用者のファイルの控えdef.rs"]
mod 利用者のファイルの控えdef;
#[path = "利用者のファイルの控えの持ち主def.rs"]
mod 利用者のファイルの控えの持ち主def;
#[path = "利用者のファイルの控えの読み取り.rs"]
mod 利用者のファイルの控えの読み取り;
#[path = "半径に対する距離の比def.rs"]
mod 半径に対する距離の比def;
#[path = "取り消しとやり直しの変化kind.rs"]
mod 取り消しとやり直しの変化kind;
#[path = "取り消しとやり直しの項目def.rs"]
mod 取り消しとやり直しの項目def;
#[path = "型を消したファイルdef.rs"]
mod 型を消したファイルdef;
#[path = "型を消したファイルの種類def.rs"]
mod 型を消したファイルの種類def;
#[path = "塊のバイト列def.rs"]
mod 塊のバイト列def;
#[path = "塊の識別子def.rs"]
mod 塊の識別子def;
#[path = "塊の識別子の発行元def.rs"]
mod 塊の識別子の発行元def;
#[path = "塊の識別子の発行元の生成error.rs"]
mod 塊の識別子の発行元の生成error;
#[path = "壊れていたファイルの退避error.rs"]
mod 壊れていたファイルの退避error;
#[path = "外の書き換えkind.rs"]
mod 外の書き換えkind;
#[path = "外の書き換えの判定.rs"]
mod 外の書き換えの判定;
#[path = "外の書き換えの扱いdef.rs"]
mod 外の書き換えの扱いdef;
#[path = "外の様子を調べた結果def.rs"]
mod 外の様子を調べた結果def;
#[path = "実体の表記def.rs"]
mod 実体の表記def;
#[path = "容れ物のread_error.rs"]
mod 容れ物のread_error;
#[path = "容れ物のファイルの確認error.rs"]
mod 容れ物のファイルの確認error;
#[path = "容れ物の固定の識別値def.rs"]
mod 容れ物の固定の識別値def;
#[path = "容れ物の書き込み済み情報def.rs"]
mod 容れ物の書き込み済み情報def;
#[path = "容れ物の見出しdef.rs"]
mod 容れ物の見出しdef;
#[path = "容れ物の読み込み情報def.rs"]
mod 容れ物の読み込み情報def;
#[path = "容れ物の読み込み結果def.rs"]
mod 容れ物の読み込み結果def;
#[path = "履歴の上限の件数def.rs"]
mod 履歴の上限の件数def;
#[path = "履歴の位置def.rs"]
mod 履歴の位置def;
#[path = "履歴の大きさの上限def.rs"]
mod 履歴の大きさの上限def;
#[path = "履歴の通し番号def.rs"]
mod 履歴の通し番号def;
#[path = "履歴の項目def.rs"]
mod 履歴の項目def;
#[path = "履歴の項目の中身def.rs"]
mod 履歴の項目の中身def;
#[path = "履歴の項目の大きさdef.rs"]
mod 履歴の項目の大きさdef;
#[path = "座標軸def.rs"]
mod 座標軸def;
#[path = "影響半径def.rs"]
mod 影響半径def;
#[path = "影響半径の生成error.rs"]
mod 影響半径の生成error;
#[path = "後から確定する控えdef.rs"]
mod 後から確定する控えdef;
#[path = "戻した結果def.rs"]
mod 戻した結果def;
#[path = "指摘の内容def.rs"]
mod 指摘の内容def;
#[path = "操作の名前def.rs"]
mod 操作の名前def;
#[path = "操作の履歴def.rs"]
mod 操作の履歴def;
#[path = "明示の保存error.rs"]
mod 明示の保存error;
#[path = "明示の保存kind.rs"]
mod 明示の保存kind;
#[path = "明示の保存の成功kind.rs"]
mod 明示の保存の成功kind;
#[path = "是正方法def.rs"]
mod 是正方法def;
#[path = "書き戻した結果def.rs"]
mod 書き戻した結果def;
#[path = "書き戻しの可否def.rs"]
mod 書き戻しの可否def;
#[path = "書き手へ渡す内容def.rs"]
mod 書き手へ渡す内容def;
#[path = "書き終えた保存の結果def.rs"]
mod 書き終えた保存の結果def;
#[path = "最後の保存を捨てて開いたことの知らせdef.rs"]
mod 最後の保存を捨てて開いたことの知らせdef;
#[path = "検査した件数def.rs"]
mod 検査した件数def;
#[path = "検査できるファイルdef.rs"]
mod 検査できるファイルdef;
#[path = "検査の指摘def.rs"]
mod 検査の指摘def;
#[path = "検査の結果def.rs"]
mod 検査の結果def;
#[path = "欄の値def.rs"]
mod 欄の値def;
#[path = "欄の変更def.rs"]
mod 欄の変更def;
#[path = "欄の数値def.rs"]
mod 欄の数値def;
#[path = "欄の書き換えの可否def.rs"]
mod 欄の書き換えの可否def;
#[path = "欄の番号def.rs"]
mod 欄の番号def;
#[path = "欄の色def.rs"]
mod 欄の色def;
#[path = "欄の色の成分def.rs"]
mod 欄の色の成分def;
#[path = "欄の見出しdef.rs"]
mod 欄の見出しdef;
#[path = "欄の選択肢def.rs"]
mod 欄の選択肢def;
#[path = "減衰の割合def.rs"]
mod 減衰の割合def;
#[path = "減衰の形def.rs"]
mod 減衰の形def;
#[path = "直下の項目の形kind.rs"]
mod 直下の項目の形kind;
#[path = "確認済みの新しい保存先def.rs"]
mod 確認済みの新しい保存先def;
#[path = "確認済みの移った先def.rs"]
mod 確認済みの移った先def;
#[path = "移った先へ替えられない理由kind.rs"]
mod 移った先へ替えられない理由kind;
#[path = "移った先を探したresult.rs"]
mod 移った先を探したresult;
#[path = "移った先を探した結果def.rs"]
mod 移った先を探した結果def;
#[path = "種類の拡張子とプロジェクトフォルダーdef.rs"]
mod 種類の拡張子とプロジェクトフォルダーdef;
#[path = "種類の登録簿とプロジェクトフォルダーdef.rs"]
mod 種類の登録簿とプロジェクトフォルダーdef;
#[path = "種類付き開いているファイルdef.rs"]
mod 種類付き開いているファイルdef;
#[path = "素材kind.rs"]
mod 素材kind;
#[path = "組んだ保存の内容def.rs"]
mod 組んだ保存の内容def;
#[path = "編集できるファイルdef.rs"]
mod 編集できるファイルdef;
#[path = "編集ファイルと保存先の控えdef.rs"]
mod 編集ファイルと保存先の控えdef;
#[path = "編集ファイルの更新番号def.rs"]
mod 編集ファイルの更新番号def;
#[path = "編集ファイルを開くerror.rs"]
mod 編集ファイルを開くerror;
#[path = "自動で書き戻すファイルdef.rs"]
mod 自動で書き戻すファイルdef;
#[path = "自動保存error.rs"]
mod 自動保存error;
#[path = "自動保存error_list.rs"]
mod 自動保存error_list;
#[path = "自動保存のファイルdef.rs"]
mod 自動保存のファイルdef;
#[path = "自動保存のファイルと失敗の通知状態def.rs"]
mod 自動保存のファイルと失敗の通知状態def;
#[path = "自動保存の使い方def.rs"]
mod 自動保存の使い方def;
#[path = "自動保存の候補def.rs"]
mod 自動保存の候補def;
#[path = "自動保存の候補list.rs"]
mod 自動保存の候補list;
#[path = "自動保存の失敗の通知状態def.rs"]
mod 自動保存の失敗の通知状態def;
#[path = "自動保存の復旧def.rs"]
mod 自動保存の復旧def;
#[path = "自動保存の有無def.rs"]
mod 自動保存の有無def;
#[path = "自動保存の組み方def.rs"]
mod 自動保存の組み方def;
#[path = "読み書きする保存の形のバージョンdef.rs"]
mod 読み書きする保存の形のバージョンdef;
#[path = "読めずに飛ばした項目の内訳def.rs"]
mod 読めずに飛ばした項目の内訳def;
#[path = "読めなかった理由kind.rs"]
mod 読めなかった理由kind;
#[path = "読めなかった理由の判定def.rs"]
mod 読めなかった理由の判定def;
#[path = "識別子の付いた塊def.rs"]
mod 識別子の付いた塊def;
#[path = "適用したコマンドlist.rs"]
mod 適用したコマンドlist;
#[path = "適用した結果def.rs"]
mod 適用した結果def;
#[path = "重大度def.rs"]
mod 重大度def;
#[path = "開いた編集ファイルと読み込み情報def.rs"]
mod 開いた編集ファイルと読み込み情報def;
#[path = "開いているファイルlist.rs"]
mod 開いているファイルlist;
#[path = "開いているファイルの知らせの受け手def.rs"]
mod 開いているファイルの知らせの受け手def;
#[path = "開いているファイルの管理def.rs"]
mod 開いているファイルの管理def;
#[path = "開いている編集ファイルdef.rs"]
mod 開いている編集ファイルdef;
#[path = "開いている編集ファイルの識別子def.rs"]
mod 開いている編集ファイルの識別子def;
#[path = "開いている編集ファイルの識別子と更新番号def.rs"]
mod 開いている編集ファイルの識別子と更新番号def;
#[path = "開いている編集ファイルの識別子の発行元def.rs"]
mod 開いている編集ファイルの識別子の発行元def;
#[path = "開発バージョンの番号def.rs"]
mod 開発バージョンの番号def;

pub use アセットの参照の表def::アセットの参照の表;
pub use アセットの要約def::アセットの要約;
pub use アセットの要約の表def::アセットの要約の表;
pub use アセットの識別子def::{アセットの識別子, アセットの識別子の生成Error};
pub use アセットの識別子で開くerror::アセットの識別子で開くError;
pub use アセットの識別子と参照先def::アセットの識別子と参照先;
pub use アセットの識別子の表def::{アセットの識別子の表, アセットの識別子の表の項目, アセットの識別子の表へ入れなかったError, アセットの識別子の表へ入れなかったファイル};
pub use インスペクターの欄def::インスペクターの欄;
pub use エディターでの使用状況def::エディターでの使用状況;
pub use エディターでの使用状況の判定error::エディターでの使用状況の判定Error;
pub use エディターの利用者ごとの設定のパスの宣言::{エディターの利用者ごとの設定のパス, エディターの設定のディレクトリのパス};
pub use ファイルと使い回す符号化結果def::ファイルと使い回す符号化結果;
pub use ファイルの位置の種類kind::ファイルの位置の種類Kind;
pub use ファイルの保存先の変換error::ファイルの保存先の変換Error;
pub use ファイルの名前を付けて保存error::ファイルの名前を付けて保存Error;
pub use ファイルの拡張子def::ファイルの拡張子;
pub use ファイルの種類def::ファイルの種類;
pub use ファイルの種類の名前def::ファイルの種類の名前;
pub use ファイルの種類の登録簿def::{ファイルの種類の登録Error, ファイルの種類の登録簿, ファイルの種類の登録簿のビルダー};
pub use ファイルの追加error::ファイルの追加Error;
pub use ファイルを閉じたかresult::ファイルを閉じたかResult;
pub use プロジェクトの中身def::プロジェクトの中身;
pub use プロジェクトの中身のファイルdef::プロジェクトの中身のファイル;
pub use プロジェクトの名前def::{プロジェクトの名前, プロジェクトの名前の生成Error};
pub use プロジェクトの置き先def::プロジェクトの置き先;
pub use プロジェクトの見分けdef::プロジェクトの見分け;
pub use プロジェクトの識別子def::{プロジェクトの識別子, プロジェクトの識別子の生成Error};
pub use プロジェクトフォルダーdef::{プロジェクトフォルダー, プロジェクトフォルダーからの相対パスの変換Error};
pub use プロジェクトフォルダーからの相対パスdef::{プロジェクトフォルダーからの相対パス, プロジェクトフォルダーからの相対パスの生成Error};
pub use プロジェクトフォルダーの下の保存先def::プロジェクトフォルダーの下の保存先;
pub use プロジェクトフォルダーの中のファイルの位置def::プロジェクトフォルダーの中のファイルの位置;
pub use プロジェクトフォルダーの中のフォルダーの位置def::プロジェクトフォルダーの中のフォルダーの位置;
pub use プロジェクトフォルダーの実体def::try_同じプロジェクトフォルダーか;
pub use プロジェクトフォルダーの直下の項目def::プロジェクトフォルダーの直下の項目;
pub use プロジェクトフォルダーをたどった結果def::プロジェクトフォルダーをたどった結果;
pub use リリースバージョンの番号def::リリースバージョンの番号;
pub use 乱数の128ビット値def::乱数の128ビット値;
pub use 使用中のプロジェクトフォルダーdef::使用中のプロジェクトフォルダー;
pub use 使用中のプロジェクトフォルダーの生成error::使用中のプロジェクトフォルダーの生成Error;
pub use 保存した時点def::保存した時点;
pub use 保存できるファイルdef::保存できるファイル;
pub use 保存の内容def::保存の内容;
pub use 保存の内容の形def::保存の内容の形;
pub use 保存の形のバージョンdef::保存の形のバージョン;
pub use 保存の形のバージョンの確認error::保存の形のバージョンの確認Error;
pub use 保存先def::保存先;
pub use 保存先の今の様子def::保存先の今の様子;
pub use 保存先の入出力error::保存先の入出力Error;
pub use 保存先の書き換えerror::保存先の書き換えError;
pub use 保存先の観測の番号def::保存先の観測の番号;
pub use 先頭データと塊の列def::先頭データと塊の列;
pub use 先頭データのアセットの識別子error::先頭データのアセットの識別子Error;
pub use 入出力の向きdef::入出力の向き;
pub use 再生中の世界の見せ方def::再生中の世界の見せ方;
pub use 再生中の世界への書き込みdef::再生中の世界への書き込み;
pub use 再生中の欄の名前def::再生中の欄の名前;
pub use 再生中の欄の識別子def::再生中の欄の識別子;
pub use 再生中の物def::再生中の物;
pub use 再生中の物の名前def::再生中の物の名前;
pub use 半径に対する距離の比def::半径に対する距離の比;
pub use 取り消しとやり直しの変化kind::取り消しとやり直しの変化Kind;
pub use 取り消しとやり直しの項目def::取り消しとやり直しの項目;
pub use 型を消したファイルdef::型を消したファイル;
pub use 塊のバイト列def::塊のバイト列;
pub use 塊の識別子def::塊の識別子;
pub use 塊の識別子の発行元def::塊の識別子の発行元;
pub use 塊の識別子の発行元の生成error::塊の識別子の発行元の生成Error;
pub use 壊れていたファイルの退避error::壊れていたファイルの退避Error;
pub use 外の書き換えkind::外の書き換えKind;
pub use 外の書き換えの扱いdef::外の書き換えの扱い;
pub use 外の様子を調べた結果def::外の様子を調べた結果;
pub use 容れ物のread_error::容れ物のreadError;
pub use 容れ物の固定の識別値def::容れ物の固定の識別値;
pub use 容れ物の書き込み済み情報def::容れ物の書き込み済み情報;
pub use 容れ物の見出しdef::容れ物の見出し;
pub use 容れ物の読み込み結果def::容れ物の読み込み結果;
pub use 履歴の上限の件数def::{履歴の上限の件数, 履歴の上限の件数の生成Error};
pub use 履歴の位置def::履歴の位置;
pub use 履歴の大きさの上限def::履歴の大きさの上限;
pub use 履歴の通し番号def::履歴の通し番号;
pub use 履歴の項目の大きさdef::履歴の項目の大きさ;
pub use 座標軸def::座標軸;
pub use 影響半径def::影響半径;
pub use 影響半径の生成error::影響半径の生成Error;
pub use 戻した結果def::戻した結果;
pub use 指摘の内容def::{指摘の内容, 指摘の内容の生成Error};
pub use 描画アセットの控えdef::{描画の控えの変更番号, 描画の控えの版, 描画アセットの版};
pub use 操作の名前def::操作の名前;
pub use 明示の保存error::明示の保存Error;
pub use 明示の保存の成功kind::明示の保存の成功Kind;
pub use 是正方法def::{是正方法, 是正方法の生成Error};
pub use 書き戻した結果def::書き戻した結果;
pub(crate) use 書き戻しの可否def::書き戻しの可否;
pub use 書き終えた保存の結果def::書き終えた保存の結果;
pub use 最後の保存を捨てて開いたことの知らせdef::最後の保存を捨てて開いたことの知らせ;
pub use 検査した件数def::検査した件数;
pub use 検査できるファイルdef::検査できるファイル;
pub use 検査の指摘def::検査の指摘;
pub use 検査の結果def::検査の観測結果;
pub use 欄の値def::欄の値;
pub use 欄の変更def::欄の変更;
pub use 欄の数値def::{欄の数値, 欄の数値の置き換えError};
pub use 欄の書き換えの可否def::欄の書き換えの可否;
pub use 欄の番号def::欄の番号;
pub use 欄の色def::欄の色;
pub use 欄の色の成分def::欄の色の成分;
pub use 欄の見出しdef::欄の見出し;
pub use 欄の選択肢def::欄の選択肢;
pub use 減衰の割合def::減衰の割合;
pub use 減衰の形def::減衰の形;
pub use 直下の項目の形kind::直下の項目の形Kind;
pub use 確認済みの新しい保存先def::確認済みの新しい保存先;
pub use 確認済みの移った先def::確認済みの移った先;
pub use 移った先へ替えられない理由kind::移った先へ替えられない理由Kind;
pub use 移った先を探したresult::移った先を探したResult;
pub use 移った先を探した結果def::移った先を探した結果;
pub use 種類の拡張子とプロジェクトフォルダーdef::種類の拡張子とプロジェクトフォルダー;
pub use 種類の登録簿とプロジェクトフォルダーdef::種類の登録簿とプロジェクトフォルダー;
pub use 素材kind::素材Kind;
pub use 編集できるファイルdef::編集できるファイル;
pub use 編集ファイルの更新番号def::編集ファイルの更新番号;
pub use 編集ファイルを開くerror::編集ファイルを開くError;
pub use 自動で書き戻すファイルdef::自動で書き戻すファイル;
pub use 自動保存error::{自動保存Error, 自動保存の操作};
pub use 自動保存error_list::自動保存ErrorList;
pub use 自動保存の使い方def::自動保存の使い方;
pub use 自動保存の候補list::自動保存の候補List;
pub use 自動保存の復旧def::自動保存の復旧;
pub use 自動保存の有無def::自動保存の有無;
pub use 自動保存の組み方def::自動保存の組み方;
pub use 読み書きする保存の形のバージョンdef::読み書きする保存の形のバージョン;
pub use 読めなかった理由kind::読めなかった理由Kind;
pub use 読めなかった理由の判定def::読めなかった理由の判定;
pub use 識別子の付いた塊def::識別子の付いた塊;
pub use 適用した結果def::適用した結果;
pub use 重大度def::重大度;
pub use 開いているファイルlist::開いているファイルList;
pub use 開いているファイルの知らせの受け手def::開いているファイルの知らせの受け手;
pub use 開いているファイルの管理def::{プロジェクトの操作, プロジェクトの操作Error, プロジェクトの操作の結果, プロジェクトの項目, 入力した名前, 開いているファイルの管理};
pub use 開いている編集ファイルdef::開いている編集ファイル;
pub use 開いている編集ファイルの識別子def::開いている編集ファイルの識別子;
pub use 開いている編集ファイルの識別子と更新番号def::開いている編集ファイルの識別子と更新番号;
pub use 開いている編集ファイルの識別子の発行元def::開いている編集ファイルの識別子の発行元;
pub use 開発バージョンの番号def::開発バージョンの番号;

/// @purpose パスの基盤の型と宣言のマクロ。保存先が絶対ファイルパスを持つため、層3より上の層(道具のコアと画面とエディターの実行ファイル)はこの再公開からパスの基盤を使う。
pub use blitz_file::{
    ディレクトリ名, パスの木, ファイルの開き方, ファイル名, ルートの生成Error, 名前の生成Error, 拡張子, 相対ディレクトリパス, 相対ファイルパス, 絶対ディレクトリパス, 絶対ファイルパス
};
