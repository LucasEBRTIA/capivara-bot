
public class GeradorDeMovimentosPossiveis {
	
	public static boolean DEBUG = false;

	public GeradorDeMovimentosPossiveis() {
		
	}
	
	
	public static boolean ehInteiro( String s ) {
	    char[] c = s.toCharArray();
	    boolean d = true;
	    for ( int i = 0; i < c.length; i++ ) {
	        if ( !Character.isDigit( c[ i ] ) ) {
	            d = false;
	            break;
	        }
	    }
	    return d;
	}
	
	public static String[][] converteParaMatriz(String estado) {
		estado = estado.trim().split("\\s+")[0];
		String[][] possiveis = new String[8][8];
		int i=0;
		for(int y=0;y<8;y++) {
			for(int x=0;x<8;x++) {
				if(ehInteiro(""+estado.charAt(i)) == false) {
					possiveis[y][x]=""+estado.charAt(i);
				}else {
					String a =""+estado.charAt(i);
					int t=Integer.parseInt(a);
					for(int o=0;o<t;o++) {
						possiveis[y][x]="";
						x++;
					}
					x--;
				}
				i++;
			}
			i++;
		}
		return possiveis;
	}
	
	public static String converteParaString(String possiveis[][]) {
		String possivel = new String();
		if (DEBUG) {
			System.out.println("------------------------------------------------");
			for(int y=0;y<8;y++) {
				for(int x=0;x<8;x++) {
					if(possiveis[y][x].equals("")) {
						System.out.print("-");
					}else{
						System.out.print(possiveis[y][x]);
					}
				}
				System.out.println();
			}
			System.out.println("------------------------------------------------");
		}
		for(int i=0; i<=7; i++) {
			int casaVazia=0;
			for(int j=0; j<=7; j++) {
				if(possiveis[i][j].equals("")) {
					casaVazia++;
				}
				if(casaVazia>0 && !possiveis[i][j].equals("")) {
					possivel+=casaVazia;
					casaVazia=0;
				}
				if(casaVazia==0){
					possivel+=possiveis[i][j];
				}
			}
			if(casaVazia>0) {
				possivel+=casaVazia;
				casaVazia=0;
			}
			if(i!=7) {
				possivel+="/";
			}
	    }
		if (DEBUG) {
			System.out.println(possivel);
		}
		return possivel;
	}
	
	
	public static boolean verificacaoDeMaiuscula(String letra) {
		if(letra.equals("P")||letra.equals("R")||letra.equals("N")||letra.equals("B")||letra.equals("Q")||letra.equals("K")) {
			return true;
		}else {
			return false;
		}
	}
	
	public static String formadorDeCoordenadas(int x, int y) {
		String coordenadasEmXadres = "";
		if(x==0) {
			coordenadasEmXadres+="A";
		}else if(x==1) {
			coordenadasEmXadres+="B";
		}else if(x==2) {
			coordenadasEmXadres+="C";
		}else if(x==3) {
			coordenadasEmXadres+="D";
		}else if(x==4) {
			coordenadasEmXadres+="E";
		}else if(x==5) {
			coordenadasEmXadres+="F";
		}else if(x==6) {
			coordenadasEmXadres+="G";
		}else if(x==7) {
			coordenadasEmXadres+="H";
		}
		return coordenadasEmXadres+=8-y;
	}
	
}
