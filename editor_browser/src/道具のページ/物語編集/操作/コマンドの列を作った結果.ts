import type { 物語帳のコマンドの素データ } from '../../../生成/物語編集.ts'
import type { 入力位置の移動先 } from './入力位置の移動先.ts'
import type { 文字の欄の変更先 } from './文字の欄の変更先.ts'

// 変更先と文とは、文字の欄1つと、その欄へ送る(または物語帳がすでに持つ)文の組のことである。
export interface 変更先と文 {
    readonly 変更先: 文字の欄の変更先
    readonly 文: string
}

// 適用後の変化とは、コマンドの列が適用されたときだけ、ページの状態に起こす変化のことである。
// 章の選び直しは、足した章へ移ることと、消した章の代わりへ移ることの2つである。
export interface 適用後の変化 {
    readonly 入力位置の移動先: 入力位置の移動先 | undefined
    readonly 章の選び直し: 章の選び直し | undefined
}

export type 章の選び直し =
    | { readonly 種類: '足した章へ'; readonly 章: string }
    | { readonly 種類: '消した章の代わりへ'; readonly 消した章: string; readonly 代わり: string | undefined }

// 食い違いとは、下書きのコピーが最後に映した物語帳の変更先の値と違うか、変更先が無いために、列全体を送らずに止めたことである。
export interface 食い違い {
    readonly 種類: '食い違った'
    readonly 変更先: 文字の欄の変更先
}

// 分割を送れないとは、分割の入力位置が指す文(入力欄の文)と、分割で割る文(下書きの文)が違うため、列全体を送らずに止めたことである。
// 前の送信が返る前に打ち続けたときに起きる。止めたことを利用者へ見せるため、変更先の下書きを分割を送れなかった状態にして残す。
export interface 分割を送れない {
    readonly 種類: '分割を送れない'
    readonly 変更先: 文字の欄の変更先
}

// コマンドの列を作った結果とは、操作から、送るコマンドの列か、送らない理由を決めた結果のことである。
// 送る下書きは、コマンドの列に文を変えるコマンドとして含めた下書きであり、送れなければ未送信の状態にして残し、送れれば整理する。
// 帳と同じ文は、下書きの文が最後に映した物語帳の値とすでに同じで、送らなくてよい下書きであり、すぐ整理する。
export type コマンドの列を作った結果 =
    | {
          readonly 種類: '送る'
          readonly コマンドの列: readonly 物語帳のコマンドの素データ[]
          readonly 送る下書き: readonly 変更先と文[]
          readonly 帳と同じ文: readonly 変更先と文[]
          readonly 適用後: 適用後の変化
      }
    | { readonly 種類: '送らない'; readonly 帳と同じ文: readonly 変更先と文[] }
    | 食い違い
    | 分割を送れない

export const 送らない: コマンドの列を作った結果 = { 種類: '送らない', 帳と同じ文: [] }

export const 変化なし: 適用後の変化 = { 入力位置の移動先: undefined, 章の選び直し: undefined }
