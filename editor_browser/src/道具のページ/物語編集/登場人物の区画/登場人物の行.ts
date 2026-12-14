import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 下書き状態欄 } from '../文字の欄/下書き状態欄.ts'
import { 一行の入力欄 } from '../文字の欄/一行の入力欄.ts'
import { 名前の行のクラス, 登場人物の行のクラス } from './style.css.ts'

// 登場人物の行とは、登場人物1人の名前を書く入力欄と、下書き状態欄と、消すボタンを組んだ部品のことである。
// 名前は文字の欄であり、確定で送る。消すボタンは確認なしで消す操作を渡す(台詞の話者として使われていれば、エディターが理由の文で断り、シェルのお知らせ欄に出る)。
export class 登場人物の行 extends DivC {
    private readonly 変更先: 文字の欄の変更先
    private readonly 名前の欄: 一行の入力欄
    private readonly 下書き状態欄: 下書き状態欄

    constructor(登場人物: string, 状態: 物語編集のページの状態) {
        super({ class: 登場人物の行のクラス })
        this.変更先 = { 種類: '登場人物の名前', 登場人物 }
        this.名前の欄 = new 一行の入力欄(状態, '名前')
        this.下書き状態欄 = new 下書き状態欄(状態)
        const 消すボタン = new 押せるボタン('消す').onClick(() => 状態.操作を渡す({ 種類: '登場人物を消す', 登場人物 }))
        this.childs([div({ class: 名前の行のクラス }).childs([this.名前の欄, 消すボタン]), this.下書き状態欄])
    }

    映す(): void {
        this.名前の欄.映す(this.変更先)
        this.下書き状態欄.映す(this.変更先)
    }
}
