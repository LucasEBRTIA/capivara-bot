import java.io.File;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public class TesteFase1 {
	private static void assertTrue(boolean cond, String msg) {
		if (!cond) {
			throw new AssertionError("FALHA: " + msg);
		}
	}

	public static void main(String[] args) throws Exception {
		// 1. Verificar ausencia de duplicatas na Torre e Dama
		String rookPos = "4k3/8/8/8/3R4/8/8/4K3";
		ArrayList<String> rookMoves = GeradorDeMovimentosPossiveis_Rook.getPossiveisMovimentosRook(rookPos);
		Set<String> rookSet = new HashSet<String>(rookMoves);
		assertTrue(rookMoves.size() == 14, "Torre no centro deve ter 14 lances, obteve " + rookMoves.size());
		assertTrue(rookSet.size() == rookMoves.size(), "Torre nao pode ter lances duplicados");

		String queenPos = "4k3/8/8/8/3Q4/8/8/4K3";
		ArrayList<String> queenMoves = GeradorDeMovimentosPossiveis_Queen.getPossiveisMovimentosQueen(queenPos);
		Set<String> queenSet = new HashSet<String>(queenMoves);
		assertTrue(queenMoves.size() == 27, "Dama no centro deve ter 27 lances, obteve " + queenMoves.size());
		assertTrue(queenSet.size() == queenMoves.size(), "Dama nao pode ter lances duplicados");

		// 2. Verificar inicializacao sem arquivo previo + aprendizado + persistencia
		File tempDb = Files.createTempFile("capivara_java_test_", ".txt").toFile();
		if (tempDb.exists()) {
			tempDb.delete();
		}
		try {
			Bot1 bot = new Bot1(tempDb.getAbsolutePath());
			String pos1 = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
			String move1 = bot.getMelhorMovimento(pos1, "");
			assertTrue(move1 != null && !move1.isEmpty(), "Primeiro lance nao pode ser vazio");

			String move2 = bot.getMelhorMovimento(move1, "");
			assertTrue(move2 != null && !move2.isEmpty(), "Segundo lance nao pode ser vazio");

			String finalState = bot.getMelhorMovimento(move2, "true");
			assertTrue(finalState.equals(move2), "Retorno de vitoria deve ser o ultimo estado jogado");
			assertTrue(tempDb.exists(), "Arquivo deve ser gravado no disco ao encerrar a partida");

			List<String> lines = Files.readAllLines(tempDb.toPath());
			assertTrue(lines.size() == 2, "Deve haver exatamente 2 estados salvos, obteve " + lines.size());

			// Verificar que as recompensas foram +1.0 e +100.0
			SalvarHistoricoBot reload = new SalvarHistoricoBot();
			reload.carregarConteudoDoArquivo(tempDb.getAbsolutePath());
			ArrayList<Double> rewards = reload.getArrayListRecompensa();
			assertTrue(rewards.size() == 2, "Recarga deve ter 2 recompensas");
			assertTrue(Math.abs(rewards.get(0) - 1.0) < 1e-6, "Estado intermediario deve valer 1.0, obteve " + rewards.get(0));
			assertTrue(Math.abs(rewards.get(1) - 100.0) < 1e-6, "Estado final vencedor deve valer 100.0, obteve " + rewards.get(1));

			// Verificar que uma nova partida nao vaza estados da anterior e nao quebra
			String moveNext = bot.getMelhorMovimento(pos1, "false");
			assertTrue(moveNext.equals(pos1), "Encerramento com false em partida vazia deve retornar o estado atual");
		} finally {
			if (tempDb.exists()) {
				tempDb.delete();
			}
		}

		System.out.println("TesteFase1: TODOS OS TESTES PASSARAM!");
	}
}
