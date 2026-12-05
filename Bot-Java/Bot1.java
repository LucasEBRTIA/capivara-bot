import java.io.IOException;
import java.util.ArrayList;
import java.util.Random;

public class Bot1 {
	SalvarHistoricoBot salvarHistoricoBot = new SalvarHistoricoBot();
	
	private String nomeArquivo = "arquivoTeste.txt";
	
	private ArrayList<String> arrayListEstado = new ArrayList<String>();
	private ArrayList<Double> arrayListRecompensa = new ArrayList<Double>();
		
	private ArrayList<String> arrayListPossiveisMovi= new ArrayList<String>();
	private ArrayList<Double> arrayListPossiveisReco= new ArrayList<Double>();
	private ArrayList<String> arrayListPossiveisMoviEmAv = new ArrayList<String>();
	
	private ArrayList<Integer> partidaAtualEstado =new ArrayList<Integer>();
	
	public Bot1() {
		this("arquivoTeste.txt");
	}

	public Bot1(String nomeArquivo) {
		this.nomeArquivo = nomeArquivo;
		try {
			salvarHistoricoBot.carregarConteudoDoArquivo(nomeArquivo);
			arrayListEstado = new ArrayList<String>(salvarHistoricoBot.getArrayListEstado());
			arrayListRecompensa = new ArrayList<Double>(salvarHistoricoBot.getArrayListRecompensa());
		} catch (IOException e) {
			throw new RuntimeException("Falha ao carregar historico inicial: " + nomeArquivo, e);
		}
	}
	
	public String getMelhorMovimento(String estado, String vitoria) throws IOException {
		arrayListPossiveisMovi.clear();
		arrayListPossiveisReco.clear();
		arrayListPossiveisMoviEmAv.clear();

		String flag = vitoria != null ? vitoria.trim() : "";
		if ("true".equalsIgnoreCase(flag)) {
			if (partidaAtualEstado.isEmpty()) {
				return estado;
			}
			int ultimoPos = partidaAtualEstado.size() - 1;
			String estadoFinal = arrayListEstado.get(partidaAtualEstado.get(ultimoPos));

			for (int i = 0; i < ultimoPos; i++) {
				int idx = partidaAtualEstado.get(i);
				arrayListRecompensa.set(idx, arrayListRecompensa.get(idx) + 1.0);
			}
			int idxFinal = partidaAtualEstado.get(ultimoPos);
			arrayListRecompensa.set(idxFinal, arrayListRecompensa.get(idxFinal) + 100.0);

			salvarHistoricoBot.setArrayListEstado(arrayListEstado);
			salvarHistoricoBot.setArrayListRecompensa(arrayListRecompensa);
			salvarHistoricoBot.salvarEstadosEmArquivo(nomeArquivo);
			partidaAtualEstado.clear();
			return estadoFinal;
		} else if ("false".equalsIgnoreCase(flag) || "fim".equalsIgnoreCase(flag)) {
			salvarHistoricoBot.setArrayListEstado(arrayListEstado);
			salvarHistoricoBot.setArrayListRecompensa(arrayListRecompensa);
			salvarHistoricoBot.salvarEstadosEmArquivo(nomeArquivo);
			partidaAtualEstado.clear();
			return estado;
		} else {
			gerarPossiveisMovimentos(estado);
			if (arrayListPossiveisMovi.isEmpty()) {
				return estado;
			}
			atualizarRecompensaDosEstadosPossiveis();
			return arrayListEstado.get(partidaAtualEstado.get(partidaAtualEstado.size() - 1));
		}
	}
	
	private void atualizarRecompensaDosEstadosPossiveis() {
		for(int i=0;i<arrayListPossiveisMovi.size();i++) {
			arrayListPossiveisReco.add(0.0);
		}
		for(int i=0;i<arrayListPossiveisMovi.size();i++) {
			if(arrayListEstado.contains(arrayListPossiveisMovi.get(i))) {
				arrayListPossiveisReco.set(i, arrayListRecompensa.get(arrayListEstado.indexOf(arrayListPossiveisMovi.get(i))));
			}
		}
		String Movimento =verificacaoDaRecompensa();
		if(arrayListEstado.contains(Movimento)) {
			partidaAtualEstado.add(arrayListEstado.indexOf(Movimento));
		}else {
			arrayListEstado.add(Movimento);
			arrayListRecompensa.add(0.0);
			partidaAtualEstado.add(arrayListEstado.size()-1);
		}
	}
	
	
	
	
	private void gerarPossiveisMovimentos(String estado) {
						
		ArrayList<String> movimentosPossiveisPawn = GeradorDeMovimentosPossiveis_Pawn.getPossiveisMovimentosPawn(estado);
		ArrayList<String> movimentosPossiveisBishop = GeradorDeMovimentosPossiveis_Bishop.getPossiveisMovimentosBishop(estado);
		ArrayList<String> movimentosPossiveisKnight = GeradorDeMovimentosPossiveis_Knight.getPossiveisMovimentosKnight(estado);
		ArrayList<String> movimentosPossiveisRook = GeradorDeMovimentosPossiveis_Rook.getPossiveisMovimentosRook(estado);
		ArrayList<String> movimentosPossiveisQueen = GeradorDeMovimentosPossiveis_Queen.getPossiveisMovimentosQueen(estado);
		ArrayList<String> movimentosPossiveisKing = GeradorDeMovimentosPossiveis_King.getPossiveisMovimentosKing(estado);
				
		concatenaMovimentosPossiveis(movimentosPossiveisPawn);
		concatenaMovimentosPossiveis(movimentosPossiveisBishop);
		concatenaMovimentosPossiveis(movimentosPossiveisKnight);
		concatenaMovimentosPossiveis(movimentosPossiveisRook);
		concatenaMovimentosPossiveis(movimentosPossiveisQueen);
		concatenaMovimentosPossiveis(movimentosPossiveisKing);
	}
	
	
	private void concatenaMovimentosPossiveis(ArrayList<String> movimentosGerados) {
		for (int i=0; i<movimentosGerados.size(); i++) {
			int e = movimentosGerados.get(i).indexOf(":");
			arrayListPossiveisMovi.add(movimentosGerados.get(i).substring(0, e));
			arrayListPossiveisMoviEmAv.add(movimentosGerados.get(i).substring(e+1));
		}
	}
	
	
	private int geraNumeroAleatorio(int i) {
		Random random=new Random();
		return random.nextInt(i);
	}
	
	private String verificacaoDaRecompensa() {
		ArrayList<String> arrayListMaiorReco = new ArrayList<String>();
		double maior=arrayListPossiveisReco.get(0);
		for (int i = 0; i < arrayListPossiveisReco.size(); i++) {
			if(arrayListPossiveisReco.get(i)>maior) {
				maior=arrayListPossiveisReco.get(i);
			}
		}
		for (int i = 0; i < arrayListPossiveisReco.size(); i++) {
			if(arrayListPossiveisReco.get(i)==maior) {
				arrayListMaiorReco.add(arrayListPossiveisMovi.get(i));
			}
		}
		if(arrayListMaiorReco.size()==1) {
			return arrayListMaiorReco.get(0);
		}else {
			return arrayListMaiorReco.get(geraNumeroAleatorio(arrayListMaiorReco.size()));
		}
	}
}
