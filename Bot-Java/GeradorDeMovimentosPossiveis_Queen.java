import java.util.ArrayList;

public class GeradorDeMovimentosPossiveis_Queen {
	
	public GeradorDeMovimentosPossiveis_Queen() {
		
	}
	
	public static ArrayList<String> getPossiveisMovimentosQueen(String estado) {
		String[][] matrizTabuleiro = GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
		ArrayList<String> movimentosPossiveis = new ArrayList<String>();
		ArrayList<Integer> arrayListX = new ArrayList<Integer>();
		ArrayList<Integer> arrayListY = new ArrayList<Integer>();
		
		for(int y=0;y<8;y++) {
			for(int x=0;x<8;x++) {
				if(matrizTabuleiro[y][x].equals("Q")) {
					arrayListX.add(x);
					arrayListY.add(y);
				}
			}
		}
		
		//rnbqkbnr/pppppppp/8/4Q3/8/8/PPPPPPPP/RNB1KBNR
		// logica para verificar os movimentos possiveis dos peoes
		for(int i=0;i<arrayListX.size();i++) {
			int possivelY=0;
			int possivelX=0;
			
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)+o;
				possivelX=arrayListX.get(i);
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)-o;
				possivelX=arrayListX.get(i);
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i);
				possivelX=arrayListX.get(i)-o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i);
				possivelX=arrayListX.get(i)+o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)+o;
				possivelX=arrayListX.get(i)+o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}	
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)+o;
				possivelX=arrayListX.get(i)-o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)-o;
				possivelX=arrayListX.get(i)+o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
			for(int o=1;o<=8;o++) {
				possivelY=arrayListY.get(i)-o;
				possivelX=arrayListX.get(i)-o;
				
				if(possivelY>=0 && possivelX>=0 && possivelY<8 && possivelX<8) {
					if(matrizTabuleiro[possivelY][possivelX].equals("") && GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
					}else if(GeradorDeMovimentosPossiveis.verificacaoDeMaiuscula(matrizTabuleiro[possivelY][possivelX])==false) {
						matrizTabuleiro[possivelY][possivelX]=matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)];
						matrizTabuleiro[arrayListY.get(i)][arrayListX.get(i)]="";
						movimentosPossiveis.add(GeradorDeMovimentosPossiveis.converteParaString(matrizTabuleiro)
								+":"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(arrayListX.get(i), arrayListY.get(i))
								+";"+GeradorDeMovimentosPossiveis.formadorDeCoordenadas(possivelX, possivelY));
						matrizTabuleiro=GeradorDeMovimentosPossiveis.converteParaMatriz(estado);
						break;
					}else {
						break;
					}
				}
			}
		}
		return movimentosPossiveis;
	}
	
	
}
