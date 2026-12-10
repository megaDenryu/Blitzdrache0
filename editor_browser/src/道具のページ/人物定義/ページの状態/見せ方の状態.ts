import type { 人物定義の表示用の素データ, 場面の表示用の素データ, 進行の表の表示用の素データ } from '../../../生成/人物定義.ts'

// 表示とは、エディタ領域に出す内容の切り替えのことである。人物の欄を出す「人物」と、章×時間帯の表と会話を出す「会話」の2つがある。
export type 表示 = '人物' | '会話'

// 選んでいるマスとは、章×時間帯の表で押したマスのことである。番号は、進行の定義の章の名前と時間帯の名前の、0からの位置である。
export interface 選んでいるマス {
    readonly 章: number
    readonly 時間帯: number
}

// 選んでいる場面とは、選んでいる場面の番号(0から)と、その場面の素データの組のことである。
export interface 選んでいる場面 {
    readonly 番号: number
    readonly 場面: 場面の表示用の素データ
}

// 見せ方の状態とは、人物定義の中身ではなく、画面をどう見せているか(表示・選んでいる場面・選んでいるマス)だけを持つ値のことである。
// 選んでいる場面は、場面の番号(0から)で持つ。範囲の外の番号は置かない。変わったかを戻り値で返し、購読者への知らせは、ページの状態が出す。
// 幅の区分が変わって配置が作り直されても選択が残るように、配置でなくここに持つ。
export class 見せ方の状態 {
    private 表示の今: 表示 = '人物'
    private 場面の番号の今: number | undefined
    private マスの今: 選んでいるマス | undefined

    表示(): 表示 {
        return this.表示の今
    }

    場面の番号(): number | undefined {
        return this.場面の番号の今
    }

    マス(): 選んでいるマス | undefined {
        return this.マスの今
    }

    表示を置く(表示: 表示): boolean {
        if (this.表示の今 === 表示) return false
        this.表示の今 = 表示
        return true
    }

    // 番号が0以上で場面の数より小さい整数のときだけ選ぶ。選んでいる場面が変わったか。
    場面を選ぶ(番号: number, 場面の数: number): boolean {
        if (!Number.isInteger(番号) || 番号 < 0 || 番号 >= 場面の数 || 番号 === this.場面の番号の今) return false
        this.場面の番号の今 = 番号
        return true
    }

    // 番号に当たる場面が素データに無ければ undefined を返す。
    選んでいる場面(素データ: 人物定義の表示用の素データ | undefined): 選んでいる場面 | undefined {
        const 番号 = this.場面の番号の今
        const 場面 = 番号 === undefined ? undefined : 素データ?.場面list[番号]
        return 番号 === undefined || 場面 === undefined ? undefined : { 番号, 場面 }
    }

    // 章と時間帯が、表の章の名前と時間帯の名前の範囲の中のときだけ、そのマスを選ぶ。そのマスで選ばれる場面があれば、その場面も選ぶ。何かが変わったか。
    マスを選ぶ(章: number, 時間帯: number, 素データ: 人物定義の表示用の素データ): boolean {
        const 表 = 素データ.進行の表
        const 範囲の中か = Number.isInteger(章) && Number.isInteger(時間帯) && 0 <= 章 && 章 < 表.章の名前list.length && 0 <= 時間帯 && 時間帯 < 表.時間帯の名前list.length
        if (!範囲の中か) return false
        const マスが変わった = this.マスの今?.章 !== 章 || this.マスの今.時間帯 !== 時間帯
        this.マスの今 = { 章, 時間帯 }
        const 場面 = 表.マスlist.find((マス) => マス.章 === 章 && マス.時間帯 === 時間帯)?.選ばれる場面
        const 場面が変わった = 場面 !== undefined && 場面 !== null && this.場面を選ぶ(場面, 素データ.場面list.length)
        return マスが変わった || 場面が変わった
    }

    // 素データが映ったとき、選んでいる場面とマスを、素データの範囲に合わせる。場面を選んでいないか、選んでいる番号が範囲の外なら先頭の場面を選ぶ(場面が0個なら選ばない)。
    // 選んでいるマスは、表の章と時間帯の数が変わって範囲の外になれば、選んでいない状態に戻す。何かが変わったか。
    素データに合わせる(場面の数: number, 表: 進行の表の表示用の素データ): boolean {
        const 場面が範囲の中か = this.場面の番号の今 !== undefined && this.場面の番号の今 < 場面の数
        const 場面の先 = 場面が範囲の中か ? this.場面の番号の今 : 場面の数 > 0 ? 0 : undefined
        const マスが範囲の中か = this.マスの今 === undefined || (this.マスの今.章 < 表.章の名前list.length && this.マスの今.時間帯 < 表.時間帯の名前list.length)
        const 変わった = 場面の先 !== this.場面の番号の今 || !マスが範囲の中か
        this.場面の番号の今 = 場面の先
        if (!マスが範囲の中か) this.マスの今 = undefined
        return 変わった
    }
}
