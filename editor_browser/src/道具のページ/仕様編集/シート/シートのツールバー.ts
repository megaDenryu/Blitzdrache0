import { div, DivC, label } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { シート名の欄 } from '../文字の欄/シート名の欄.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import { ラベルのクラス } from '../style.css.ts'
import { シートのツールバーのクラス, シート名の枠のクラス } from './style.css.ts'

// シートのツールバーとは、選んでいるシートの名前を書き換える欄と、そのシートを削除する操作を並べたツールバーのことである。
// 名前の欄は文字の欄であり、打つたびに送らず、確定で送る。シートが1枚のときは削除できない(編集モデルが最後の1枚を消さないため)。
export class シートのツールバー extends DivC {
    private readonly 名前の欄: 文字の欄
    private readonly 削除のボタン = new 押せるボタン('このシートを削除')

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: シートのツールバーのクラス })
        this.名前の欄 = new 文字の欄(状態)
        this.削除のボタン.onClick(() => {
            const シート = 状態.選んでいるシート()
            if (シート !== undefined) 操作.シートを削除する(シート.id)
        })
        this.childs([
            div({ class: シート名の枠のクラス }).childs([label({ class: ラベルのクラス, text: 'シートの名前' }), this.名前の欄]),
            this.削除のボタン,
        ])
    }

    映す(ファイル: 仕様データの素データ): void {
        const シート = this.状態.選んでいるシート()
        if (シート === undefined) return
        this.名前の欄.映す(new シート名の欄(シート.id), ファイル)
        this.削除のボタン.使えるかを設定する(ファイル.length > 1)
    }
}
