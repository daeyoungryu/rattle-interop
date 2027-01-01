import dev.corebridge.TextScores;
import static dev.corebridge.TextScores.Engine.*;

public class Smoke {
    public static void main(String[] args) {
        if (!TextScores.available()) throw new IllegalStateException("Missing native bridge");
        for (var backend : args.length==0 ? new TextScores.Engine[]{RUST} : new TextScores.Engine[]{RUST,RATTLE_PROCESS}) {
            int edit=TextScores.score(TextScores.EDIT, "서울🙂", "서울", backend);
            int length=TextScores.score(TextScores.LCS, "서울→부산", "서울→대전", backend);
            int distance=TextScores.score(TextScores.LCS_DISTANCE, "서울→부산", "서울→대전", backend);
            if (edit!=2 || length!=3 || distance!=4) throw new AssertionError();
            System.out.printf("%s edit=%d, lcs=%d, lcsDistance=%d%n",backend,edit,length,distance);
        }
    }
}
