import type { 会話の種類の素データKind, 変える手の素データKind } from '../../../生成/人物定義.ts'

// 文字の欄の宛先とは、文字の欄1つが書き換える先を、欄の種類と、対象の番号(または手の種類)で指す値のことである。画面の部品が作って渡す。
// 欄の種類は13である。つながりの相手・場面・会話の行は識別子を持たず、集まりの中の位置(0からの番号)で指す。変える手は、手の種類で指す。
export type 文字の欄の宛先 =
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

// 会話の行の宛先とは、文字の欄の宛先のうち、会話の行の話者か文を指すもののことである。
export type 会話の行の宛先 = Extract<文字の欄の宛先, { readonly 種類: '会話の行の話者' | '会話の行の文' }>

// 欄の鍵とは、文字の欄1つを指す文字列のことである。下書きは、この鍵で1欄1つ持つ。
export type 欄の鍵 = string

export function 宛先の鍵(宛先: 文字の欄の宛先): 欄の鍵 {
    switch (宛先.種類) {
        case '変える手の中身':
            return `${宛先.種類}:${宛先.手}`
        case 'つながりの名前の控え':
        case 'つながりの関係':
        case '場面の居場所':
        case '場面の様子':
            return `${宛先.種類}:${宛先.番号}`
        case '会話の行の話者':
        case '会話の行の文':
            return `${宛先.種類}:${宛先.場面}:${宛先.会話の種類}:${宛先.行}`
        default:
            return 宛先.種類
    }
}

// 位置で指す宛先とは、集まりの中の位置で対象を指す宛先のことである。足す・消す・動かすが適用されると、同じ宛先が別の対象を指す。
export function 位置で指す宛先か(宛先: 文字の欄の宛先): boolean {
    switch (宛先.種類) {
        case 'つながりの名前の控え':
        case 'つながりの関係':
        case '場面の居場所':
        case '場面の様子':
        case '会話の行の話者':
        case '会話の行の文':
            return true
        default:
            return false
    }
}

// 無しにできる宛先とは、空か空白だけの文字列を、値が無いこととして送る欄のことである。核は空か空白だけの文字列を断るため、そうしない。
export function 無しにできる宛先か(宛先: 文字の欄の宛先): boolean {
    switch (宛先.種類) {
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
        default:
            return false
    }
}

// 宛先の呼び名とは、欄が何の欄かを利用者の言葉で言う名前のことである。対象が無くなった下書きを見せるときに使う。番号は1から数える。
export function 宛先の呼び名(宛先: 文字の欄の宛先): string {
    switch (宛先.種類) {
        case '変える手の中身':
            return `変える手「${宛先.手}」の中身`
        case 'つながりの名前の控え':
        case 'つながりの関係':
            return `つながり${宛先.番号 + 1}番目の${宛先.種類 === 'つながりの関係' ? '関係' : '名前の控え'}`
        case '場面の居場所':
        case '場面の様子':
            return `場面${宛先.番号 + 1}の${宛先.種類 === '場面の様子' ? '様子' : '居場所'}`
        case '会話の行の話者':
        case '会話の行の文':
            return `場面${宛先.場面 + 1}の${宛先.会話の種類}の${宛先.行 + 1}行目の${宛先.種類 === '会話の行の文' ? '文' : '話者'}`
        default:
            return 宛先.種類
    }
}
