import dev.corebridge.TextScores

fun main() {
    check(TextScores.available())
    val n = TextScores.score(TextScores.EDIT, "서울🙂", "서울", TextScores.Engine.RUST)
    check(n == 2)
    println("UTF-16 distance = $n")
}
