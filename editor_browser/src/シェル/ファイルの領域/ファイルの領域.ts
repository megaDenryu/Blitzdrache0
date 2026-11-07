import { div, DivC } from 'sengen-ui'
import type { 編集ファイルの窓口, 配置 } from '../道具のページの契約/index.ts'
import type { 幅の区分 } from '../幅の区分/index.ts'
import type { ファイルタブ, ファイルタブの番号 } from '../モデル/ファイルタブ.ts'
import { 案内のクラス, ファイルの領域のクラス } from './style.css.ts'

interface 映している配置 {
    readonly 番号: ファイルタブの番号
    readonly 区分: 幅の区分
    readonly 配置: 配置<unknown>
    最後に映した素データ: unknown
}

// ファイルの領域とは、選んでいるファイルタブの道具のページの配置を入れる所のことである。ファイルを選んでいなければ案内の文を出す。
// 配置は、選んでいるタブか幅の区分が変わったときだけ作り直す。作り直さないときは、素データが変わったときだけ映し直す(入力の途中の文とフォーカスを壊さないため)。
// 素データを配置へ映すたびに、タブへ映すことを知らせる。タブは、ページが映した基準を書き、映し終えるのを待つ送信を進める。
export class ファイルの領域 extends DivC {
    private 映している: 映している配置 | null = null
    private 案内を出している = false

    constructor(private readonly 窓口を作る: (タブ: ファイルタブ) => 編集ファイルの窓口) {
        super({ class: ファイルの領域のクラス })
        this.案内を映す()
    }

    映す(タブ: ファイルタブ | null, 区分: 幅の区分): void {
        if (タブ === null) {
            this.案内を映す()
            return
        }
        const 今 = this.映している
        if (今 === null || 今.番号 !== タブ.番号 || 今.区分 !== 区分) {
            this.配置を作り直す(タブ, 区分)
        }
        this.素データを映す(タブ)
    }

    private 配置を作り直す(タブ: ファイルタブ, 区分: 幅の区分): void {
        this.映している?.配置.片付ける()
        const 窓口 = this.窓口を作る(タブ)
        const 配置 = 区分 === '広い' ? タブ.ページ.広い画面の配置を作る(窓口) : タブ.ページ.狭い画面の配置を作る(窓口)
        this.clearChildren().child(配置.部品)
        this.案内を出している = false
        this.映している = { 番号: タブ.番号, 区分, 配置, 最後に映した素データ: undefined }
    }

    private 素データを映す(タブ: ファイルタブ): void {
        const 今 = this.映している
        if (今 === null || 今.最後に映した素データ === タブ.素データ()) return
        // 注意: 映す前に知らせる。映す途中でページが送っても、映している素データの基準が付くようにするためである。
        タブ.映し始める()
        今.配置.表示用の素データを映す(タブ.素データ())
        今.最後に映した素データ = タブ.素データ()
    }

    private 案内を映す(): void {
        this.映している?.配置.片付ける()
        this.映している = null
        if (this.案内を出している) return
        this.clearChildren().child(div({ class: 案内のクラス, text: 'ファイルを開いていない。エクスプローラーから開くか、新しく作る' }))
        this.案内を出している = true
    }
}
