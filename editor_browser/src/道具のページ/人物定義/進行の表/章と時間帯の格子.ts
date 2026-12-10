import { DivC, span } from 'sengen-ui'
import type { マスの表示用の素データ, 進行の表の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態, 選んでいるマス } from '../ページの状態/index.ts'
import { マスのボタン } from './マスのボタン.ts'
import { 格子の見出しのクラス, 格子のクラス } from './style.css.ts'

// 章と時間帯の格子とは、進行の表の、行を章、列を時間帯とした格子のことである。マスは進行の定義の順に並ぶ。
// 章と時間帯の名前の並びが変わったときだけ作り直し、そのほかは、マスの中身だけを書き換える。
export class 章と時間帯の格子 extends DivC {
    private 名前の鍵 = ''
    private マスList: マスのボタン[][] = []

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 格子のクラス })
    }

    映す(表: 進行の表の表示用の素データ, 選んでいる場面: number | undefined, 選んでいるマス: 選んでいるマス | undefined): void {
        this.名前が変わったなら作り直す(表)
        const マスの索引 = new Map<string, マスの表示用の素データ>(表.マスlist.map((マス): [string, マスの表示用の素データ] => [`${マス.章}:${マス.時間帯}`, マス]))
        表.章の名前list.forEach((章の名前, 章) =>
            表.時間帯の名前list.forEach((時間帯の名前, 時間帯) => {
                const 選んでいるマスか = 選んでいるマス?.章 === 章 && 選んでいるマス.時間帯 === 時間帯
                this.マスList[章][時間帯].映す(マスの索引.get(`${章}:${時間帯}`), { 選んでいる場面, 選んでいるマスか, 呼び名: `${章の名前} × ${時間帯の名前}` })
            }),
        )
    }

    private 名前が変わったなら作り直す(表: 進行の表の表示用の素データ): void {
        const 鍵 = JSON.stringify([表.章の名前list, 表.時間帯の名前list])
        if (鍵 === this.名前の鍵) return
        this.名前の鍵 = 鍵
        this.clearChildren()
        this.setStyleCSS({ gridTemplateColumns: `minmax(4rem, auto) repeat(${表.時間帯の名前list.length}, minmax(4.5rem, 1fr))` })
        this.マスList = 表.章の名前list.map((_章の名前, 章) => 表.時間帯の名前list.map((_時間帯の名前, 時間帯) => new マスのボタン(章, 時間帯, this.状態)))
        this.child(span({ class: 格子の見出しのクラス }))
        this.childs(表.時間帯の名前list.map((時間帯の名前) => span({ class: 格子の見出しのクラス, text: 時間帯の名前 })))
        表.章の名前list.forEach((章の名前, 章) => this.章の行を足す(章, 章の名前))
    }

    private 章の行を足す(章: number, 章の名前: string): void {
        this.child(span({ class: 格子の見出しのクラス, text: 章の名前 }))
        this.childs(this.マスList[章])
    }
}
