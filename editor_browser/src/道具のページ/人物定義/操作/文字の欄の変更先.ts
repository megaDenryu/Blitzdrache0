import type { 会話の種類の素データKind, 変える手の素データKind } from '../../../生成/人物定義.ts'

// 文字の欄の変更先とは、文字の欄1つが書き換える先を、欄の種類と、対象の番号(または手の種類)で指す値のことである。画面の部品が作って渡す。
// 欄の種類は13である。つながりの相手・場面・会話の行は識別子を持たず、集まりの中の位置(0からの番号)で指す。変える手は、手の種類で指す。
export type 文字の欄の変更先 =
    | { readonly 種類: '名前' }
    | { readonly 種類: '作者' }
    | { readonly 種類: '設定' }
    | { readonly 種類: '口調' }
    | { readonly 種類: '劇薬の種' }
    | { readonly 種類: '動機の核' }
    | { readonly 種類: '変える手の中身'; readonly 手: 変える手の素データKind }
    | { readonly 種類: 'つながりの名前の控え'; readonly 番号: number }
    | { readonly 種類: 'つながりの関係'; readonly 番号: number }
    | { readonly 種類: '場面の居場所'; readonly 番号: number }
    | { readonly 種類: '場面の様子'; readonly 番号: number }
    | { readonly 種類: '会話の行の話者'; readonly 場面: number; readonly 会話の種類: 会話の種類の素データKind; readonly 行: number }
    | { readonly 種類: '会話の行の文'; readonly 場面: number; readonly 会話の種類: 会話の種類の素データKind; readonly 行: number }

// 会話の行の変更先とは、文字の欄の変更先のうち、会話の行の話者か文を指すもののことである。
export type 会話の行の変更先 = Extract<文字の欄の変更先, { readonly 種類: '会話の行の話者' | '会話の行の文' }>

// 欄の鍵とは、文字の欄1つを指す文字列のことである。下書きは、この鍵で1欄1つ持つ。
export type 欄の鍵 = string

export function 変更先の鍵(変更先: 文字の欄の変更先): 欄の鍵 {
    switch (変更先.種類) {
        case '名前':
        case '作者':
        case '設定':
        case '口調':
        case '劇薬の種':
        case '動機の核':
            return 変更先.種類
        case '変える手の中身':
            return `${変更先.種類}:${変更先.手}`
        case 'つながりの名前の控え':
        case 'つながりの関係':
        case '場面の居場所':
        case '場面の様子':
            return `${変更先.種類}:${変更先.番号}`
        case '会話の行の話者':
        case '会話の行の文':
            return `${変更先.種類}:${変更先.場面}:${変更先.会話の種類}:${変更先.行}`
    }
}

// 位置で指す変更先とは、集まりの中の位置で対象を指す変更先のことである。足す・消す・動かすが適用されると、同じ変更先が別の対象を指す。
// 欄の種類の選択肢をすべて書き、選択肢が増えたときに型検査で漏れを見つけられるようにする。
export function 位置で指す変更先か(変更先: 文字の欄の変更先): boolean {
    switch (変更先.種類) {
        case 'つながりの名前の控え':
        case 'つながりの関係':
        case '場面の居場所':
        case '場面の様子':
        case '会話の行の話者':
        case '会話の行の文':
            return true
        case '名前':
        case '作者':
        case '設定':
        case '口調':
        case '劇薬の種':
        case '動機の核':
        case '変える手の中身':
            return false
    }
}

// 無しにできる変更先とは、空か空白だけの文字列を、値が無いこととして送る欄のことである。核は空か空白だけの文字列を断るため、そうしない欄がある。
// 「無しにできる欄」の事実はここだけが持つ。文の判定と、コマンドの組み立てが、ここから読む。
export function 無しにできる変更先か(変更先: 文字の欄の変更先): boolean {
    switch (変更先.種類) {
        case '作者':
        case '設定':
        case '口調':
        case '劇薬の種':
        case '動機の核':
        case 'つながりの名前の控え':
        case 'つながりの関係':
        case '場面の居場所':
        case '場面の様子':
            return true
        case '名前':
        case '変える手の中身':
        case '会話の行の話者':
        case '会話の行の文':
            return false
    }
}
