import type { 仕様データの素データ, 仕様編集の道具のコマンドの素データ } from '../../../生成/仕様編集.ts'
import type { 編集ファイルの窓口 } from '../../../シェル/道具のページの契約/index.ts'

export type 仕様編集の窓口 = 編集ファイルの窓口<仕様編集の道具のコマンドの素データ>

// 送り先とは、送るときに使う窓口と、操作を当てる最後に映した文書の組のことである。
export interface 送り先 {
    readonly 窓口: 仕様編集の窓口
    readonly 文書: 仕様データの素データ
}

// 映しの状況とは、最後に映した文書と、今の配置の窓口を持ち、送ってよい送り先を返すもののことである。
// 配置が無い間(窓口が結ばれていない間)は、送り先を返さない。送るとき、基準を付けて古い文書を守るのはシェルである。
export class 映しの状況 {
    private 映した文書の今: 仕様データの素データ | undefined
    private 窓口の今: 仕様編集の窓口 | undefined

    映した文書(): 仕様データの素データ | undefined {
        return this.映した文書の今
    }

    窓口を結ぶ(窓口: 仕様編集の窓口): void {
        this.窓口の今 = 窓口
    }

    // 外す窓口が今の窓口でなければ、何もしない(新しい配置が先に結んだ後に、古い配置が片付けるときのため)。
    窓口を外す(窓口: 仕様編集の窓口): void {
        if (this.窓口の今 !== 窓口) return
        this.窓口の今 = undefined
    }

    映す(文書: 仕様データの素データ): void {
        this.映した文書の今 = 文書
    }

    送り先を探す(): 送り先 | undefined {
        if (this.窓口の今 === undefined || this.映した文書の今 === undefined) return undefined
        return { 窓口: this.窓口の今, 文書: this.映した文書の今 }
    }
}
