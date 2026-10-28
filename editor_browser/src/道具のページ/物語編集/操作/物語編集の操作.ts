// 物語編集の操作とは、文字の欄でない利用者の1つの操作を、対象を識別子で指して表す値のことである。画面の部品が作ってページの状態へ渡す。
// 文字の欄(ブロックの文・章の表題・章の意図メモ・登場人物の名前)は、下書きを置いて確定するため、ここには含まない。
// 分割の入力欄の文と位置は、その時点の入力欄のものを渡す。位置は UTF-16 の符号単位の数である。
export type 物語編集の操作 =
    | { readonly 種類: '章を足す' }
    | { readonly 種類: '章を消す'; readonly 章: string }
    | { readonly 種類: '台詞の話者を変える'; readonly ブロック: string; readonly 話者: string | null }
    | { readonly 種類: 'ブロックの種類を切り替える'; readonly ブロック: string }
    | { readonly 種類: 'ブロックを分割する'; readonly ブロック: string; readonly 入力欄の文: string; readonly 入力欄の位置: number }
    | { readonly 種類: 'ブロックを前と結合する'; readonly ブロック: string }
    | { readonly 種類: 'ブロックを消す'; readonly ブロック: string }
    | { readonly 種類: '場面区切りを入れる'; readonly 章: string; readonly 直前のブロック: string | null }
    | { readonly 種類: '場面区切りを消す'; readonly ブロック: string }
    | { readonly 種類: '登場人物を足す'; readonly 名前: string }
    | { readonly 種類: '登場人物を消す'; readonly 登場人物: string }
