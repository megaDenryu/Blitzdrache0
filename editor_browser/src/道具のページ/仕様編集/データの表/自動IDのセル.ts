import { SpanC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 欄の指定 } from '../文字の欄/欄の指定.ts'
import { 自動IDのセルのクラス } from './style.css.ts'

// 自動IDのセルとは、行の並びから導かれる自動IDの値を、書き換えずに見せるセルのことである。
export class 自動IDのセル extends SpanC {
    private 文の今 = ''

    constructor() {
        super({ class: 自動IDのセルのクラス })
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        const 文 = 欄.値を読む(ファイル)
        if (文 === this.文の今) return
        this.文の今 = 文
        this.setTextContent(文)
    }
}
