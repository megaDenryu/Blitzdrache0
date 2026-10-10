import { テンポの下限, テンポの上限 } from '../../../../生成/編集資源契約.ts'
import { ステップ } from './ステップ.ts'
import { 拍あたりのステップ数 } from './拍の刻み.ts'
import { 秒数 } from './秒数.ts'

// ステップの秒数は割り切れない値になるため、境目ちょうどの時刻が浮動小数の丸めで1つ手前へ落ちる。
// 数え上げの前にこの幅だけ足して、境目を跨いだ側へ寄せる。1マイクロ秒に満たない幅であり、拍の判断には影響しない。
const 境目の丸めを吸収する幅 = 1e-9

// 1分あたりの拍の数を表す値オブジェクト。ステップから秒への変換はこの型だけが持つ。
export class テンポ {
    private constructor(private readonly _値: number) {}

    public static create(値: number): テンポ {
        if (!Number.isInteger(値) || 値 < テンポの下限 || 値 > テンポの上限) {
            throw new Error(`テンポは${テンポの下限}以上${テンポの上限}以下の整数でなければなりません: ${値}`)
        }
        return new テンポ(値)
    }

    // ステップ1つ分の長さ。60秒を拍の数で割り、さらに1拍のステップ数で割る。
    public ステップ1つ分の秒数(): 秒数 {
        return 秒数.create(60 / this._値 / 拍あたりのステップ数)
    }

    public ステップ数の秒数(ステップ数: ステップ): 秒数 {
        return this.ステップ1つ分の秒数().calc倍(ステップ数.数値())
    }

    // 経過した時間が何ステップ分に当たるかを切り捨てで数える。
    public 経過した秒数のステップ数(経過: 秒数): ステップ {
        return ステップ.create(Math.floor(経過.何回分か(this.ステップ1つ分の秒数()) + 境目の丸めを吸収する幅))
    }

    public 同じか(他: テンポ): boolean {
        return this._値 === 他._値
    }

    public 数値(): number {
        return this._値
    }
}
