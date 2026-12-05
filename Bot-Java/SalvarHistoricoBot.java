import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileReader;
import java.io.FileWriter;
import java.io.IOException;
import java.util.ArrayList;

public class SalvarHistoricoBot {
		
	private BufferedReader buffRead;
	private BufferedWriter buffWriter;
	
	private ArrayList<String> arrayListEstado = new ArrayList<String>();
	private ArrayList<Double> arrayListRecompensa = new ArrayList<Double>();
	
	public void setClear() {
		this.arrayListEstado.clear();
		this.arrayListRecompensa.clear();
	}
	public void setArrayListEstado(ArrayList<String> arrayListEstado) {
		this.arrayListEstado=arrayListEstado;
	}
	
	public void setArrayListRecompensa(ArrayList<Double> arrayListRecompensa) {
		this.arrayListRecompensa=arrayListRecompensa;
	}
	
	public ArrayList<String> getArrayListEstado() {
		return (ArrayList<String>) arrayListEstado;
	}
	
	public ArrayList<Double> getArrayListRecompensa() {
		return (ArrayList<Double>) arrayListRecompensa;
	}
	
	private void abrirArquivoParaLeitura(String nomeArquivo) throws FileNotFoundException {
		buffRead = new BufferedReader(new FileReader(nomeArquivo));
	}
	
	private void abrirArquivoParaEscrita(String nomeArquivo) throws IOException {
		buffWriter = new BufferedWriter(new FileWriter(nomeArquivo));
	}
		
	public void carregarConteudoDoArquivo(String nomeArquivo) throws IOException {
		File arquivo = new File(nomeArquivo);
		if (!arquivo.exists()) {
			return;
		}
		try (BufferedReader reader = new BufferedReader(new FileReader(arquivo))) {
			String linha;
			while ((linha = reader.readLine()) != null) {
				if (linha.trim().isEmpty()) {
					continue;
				}
				separarDados(linha);
			}
		}
	}
	
	private void separarDados(String linha) {
		String[] dados = linha.split(";");
		if (dados.length < 3) {
			return;
		}
		String stringEstado = dados[1];
		double recompensaEstado = Double.parseDouble(dados[2]);
		arrayListEstado.add(stringEstado);
		arrayListRecompensa.add(recompensaEstado);		
	}
	
	private String juntarDados(int indice, String estado, double recompensa) {
		return "" + indice + ";" + estado + ";" + recompensa;
	}
	
	public void addNovoEstado(String estado, double recompensa) {
		if (arrayListEstado.contains(estado) == false) {
			arrayListEstado.add(estado);
			arrayListRecompensa.add(recompensa);
		}else {
			arrayListRecompensa.set(arrayListEstado.indexOf(estado), recompensa);
		}
	}
	
	public void salvarEstadosEmArquivo(String nomeArquivo) throws IOException {
		abrirArquivoParaEscrita(nomeArquivo);
		String dadosJuntos;
		for (int i=0; i<arrayListEstado.size(); i++) {
			dadosJuntos = juntarDados(i, arrayListEstado.get(i), arrayListRecompensa.get(i));
			buffWriter.write(dadosJuntos + "\r\n");
			buffWriter.flush();
		}
		buffWriter.close();
	}
}
