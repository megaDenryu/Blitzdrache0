import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 人物の欄のクラス } from './style.css.ts'
import { つながりの欄 } from './つながりの欄.ts'
import { プロフィールの欄 } from './プロフィールの欄.ts'
import { 見出しの欄 } from './見出しの欄.ts'

// 人物の欄とは、「人物」の表示で、見出し・プロフィール・つながりを書く欄のことである。
// 判定は素データが持つ。この欄は、素データを映し、欄の確定とボタンの操作を、ページの状態へ渡すだけである。
export class 人物の欄 extends DivC {
    private readonly 見出しの欄: 見出しの欄
    private readonly プロフィールの欄: プロフィールの欄
    private readonly つながりの欄: つながりの欄

    constructor(状態: 人物定義のページの状態) {
        super({ class: 人物の欄のクラス })
        this.見出しの欄 = new 見出しの欄(状態)
        this.プロフィールの欄 = new プロフィールの欄(状態)
        this.つながりの欄 = new つながりの欄(状態)
        this.childs([this.見出しの欄, this.プロフィールの欄, this.つながりの欄])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.見出しの欄.映す()
        this.プロフィールの欄.映す(素データ.プロフィール.動機)
        this.つながりの欄.映す(素データ)
    }

    // 名前の欄へ入力位置を置けたか。
    名前の欄へ入力位置を置く(): boolean {
        this.見出しの欄.名前の欄へ入力位置を置く()
        return true
    }
}
