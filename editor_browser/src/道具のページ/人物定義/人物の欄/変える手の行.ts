import { div, DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 変える手の素データKind } from '../../../生成/人物定義.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 行の名前のクラス, 行の枠のクラス, 行の見出しのクラス, 説明のクラス } from './style.css.ts'
import { 変える手の説明 } from './変える手の種類.ts'

// 変える手の行とは、変える手1つの名前と説明、中身を書く欄、消すボタンを組んだ部品のことである。手は種類で指し、同じ種類は2回書けない。
// 中身は文字の欄であり、確定で送る。消すボタンは、手を消す操作を渡す。
export class 変える手の行 extends DivC {
    private readonly 変更先: 文字の欄の変更先
    private readonly 中身の欄: 見出し付きの複数行欄

    constructor(手: 変える手の素データKind, 状態: 人物定義のページの状態) {
        super({ class: 行の枠のクラス })
        this.変更先 = { 種類: '変える手の中身', 手 }
        this.中身の欄 = new 見出し付きの複数行欄(状態, '中身', '空にできない。改行を含んでよい')
        const 消すボタン = new 押せるボタン('消す').onClick(() => 状態.操作を渡す({ 領域: '動機', 種類: '変える手を消す', 手 }))
        this.childs([
            div({ class: 行の見出しのクラス }).childs([span({ class: 行の名前のクラス, text: 手 }), 消すボタン]),
            div({ class: 説明のクラス, text: 変える手の説明[手] }),
            this.中身の欄,
        ])
    }

    映す(): void {
        this.中身の欄.映す(this.変更先)
    }
}
