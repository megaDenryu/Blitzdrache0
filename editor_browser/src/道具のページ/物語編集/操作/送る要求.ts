import type { 文字の欄の変更先 } from './文字の欄の変更先.ts'
import type { 物語編集の操作 } from './物語編集の操作.ts'

// 送る要求とは、送信の列に積む、利用者の1つの操作のことである。文字の欄の確定は、確定したときの文を持つ。
// コマンドの列は、送る直前に、最後に映した物語帳と下書きから作る。
export type 送る要求 =
    | { readonly 種類: '文字の欄の確定'; readonly 変更先: 文字の欄の変更先; readonly 文: string }
    | { readonly 種類: '操作'; readonly 操作: 物語編集の操作 }
