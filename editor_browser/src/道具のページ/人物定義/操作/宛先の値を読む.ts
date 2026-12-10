import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 文字の欄の宛先 } from './文字の欄の宛先.ts'
import { つながりの相手を探す, 会話の行を探す, 場面を探す } from './素データを探す.ts'

// 値が無い(null)欄は、入力欄に空の文字列として出す。
function 無しなら空(値: string | null): string {
    return 値 ?? ''
}

function つながりの欄を読む(素データ: 人物定義の表示用の素データ, 番号: number, 欄: '名前の控え' | '関係'): string | undefined {
    const 相手 = つながりの相手を探す(素データ, 番号)
    return 相手 === undefined ? undefined : 無しなら空(相手[欄])
}

function 場面の欄を読む(素データ: 人物定義の表示用の素データ, 番号: number, 欄: '居場所' | '様子'): string | undefined {
    const 場面 = 場面を探す(素データ, 番号)
    return 場面 === undefined ? undefined : 無しなら空(場面[欄])
}

// 宛先の欄の今の値を、最後に映した素データから読む。値が無い欄は空の文字列を返し、対象(手・相手・場面・会話の行)が無いときは undefined を返す。
export function 宛先の値を読む(素データ: 人物定義の表示用の素データ, 宛先: 文字の欄の宛先): string | undefined {
    switch (宛先.種類) {
        case '名前':
            return 素データ.見出し.名前
        case '作者':
            return 無しなら空(素データ.見出し.作者)
        case '設定':
            return 無しなら空(素データ.プロフィール.設定)
        case '口調':
            return 無しなら空(素データ.プロフィール.口調)
        case '劇薬の種':
            return 無しなら空(素データ.プロフィール.劇薬の種)
        case '動機の核':
            return 素データ.プロフィール.動機?.核 ?? ''
        case '変える手の中身':
            return 素データ.プロフィール.動機?.変える手list.find((手) => 手.種類 === 宛先.手)?.中身
        case 'つながりの名前の控え':
            return つながりの欄を読む(素データ, 宛先.番号, '名前の控え')
        case 'つながりの関係':
            return つながりの欄を読む(素データ, 宛先.番号, '関係')
        case '場面の居場所':
            return 場面の欄を読む(素データ, 宛先.番号, '居場所')
        case '場面の様子':
            return 場面の欄を読む(素データ, 宛先.番号, '様子')
        case '会話の行の話者':
            return 会話の行を探す(素データ, 宛先.場面, 宛先.会話の種類, 宛先.行)?.話者
        case '会話の行の文':
            return 会話の行を探す(素データ, 宛先.場面, 宛先.会話の種類, 宛先.行)?.文
    }
}
