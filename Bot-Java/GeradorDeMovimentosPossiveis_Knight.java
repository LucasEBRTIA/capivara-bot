import java.util.ArrayList;

public class GeradorDeMovimentosPossiveis_Knight {
	
	public GeradorDeMovimentosPossiveis_Knight() {
		
	}
	
	public static ArrayList<String> getPossiveisMovimentosKnight(String estado) {
		String[][] matrizTabuleiro = GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
		ArrayList<String> movimentosPossiveis = new ArrayList<String>();
		ArrayList<Integer> arrayListX = new ArrayList<Integer>();
		ArrayList<Integer> arrayListY = new ArrayList<Integer>();
		
		for(int y=0;y<8;y++) {
			for(int x=0;x<8;x++) {
				if(matrizTabuleiro[y][x].equals("N")) {
					arrayListX.add(x);
					arrayListY.add(y);
				}
			}
		}
		
		// logica para verificar os movimentos possiveis dos cavalos
		for(int i=0;i<arrayListX.size();i++) {
			int possivelY=0;
			int possivelX=0;
			
			possivelY=arrayListY.get(i)-1;
			possivelX=arrayListX.get(i)-2;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)-1;
			possivelX=arrayListX.get(i)+2;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)-2;
			possivelX=arrayListX.get(i)+1;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)-2;
			possivelX=arrayListX.get(i)-1;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)+2;
			possivelX=arrayListX.get(i)+1;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)+2;
			possivelX=arrayListX.get(i)-1;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)+1;
			possivelX=arrayListX.get(i)-2;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
			possivelY=arrayListY.get(i)+1;
			possivelX=arrayListX.get(i)+2;
			if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
				if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
					matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
					matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
					movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
							+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
							+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
					matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
				}
			}
		
		} //end for()
				
		return movimentosPossiveis;
	}
	
	
}
