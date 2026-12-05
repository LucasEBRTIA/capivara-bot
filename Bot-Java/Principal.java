import java.io.IOException;
import java.util.Scanner;

public class Principal {

	Bot1 gerarEstadoPossiveis = new Bot1();	
	Scanner tela = new Scanner(System.in);
	String estado = new String();
	String vitoria = new String();
	String movimento = new String();
	public Principal() {			
		try {
			while (true) {
				System.out.println("Digite estado: ");
				estado=tela.nextLine();
				System.out.println("Digite vitoria: ");
				vitoria=tela.nextLine();
				movimento=gerarEstadoPossiveis.getMelhorMovimento(estado, vitoria);
				System.out.println(movimento);
				
			}
		} catch (IOException e) {
			// TODO Auto-generated catch block
			e.printStackTrace();
		}
	}
	
	public static void main(String[] args) {
		new Principal();
	}

}
