// Ghidra headless post-script (E33 M1): decompiles the functions whose starts a file lists, without the
// auto-analysis. Arguments: the list, the output, the first and last address (hex). See hd_read.py.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
public class DumpSet extends GhidraScript {
  public void run() throws Exception {
    String[] a = getScriptArgs();
    List<String> L = Files.readAllLines(Paths.get(a[0]));
    List<Address> S = new ArrayList<>();
    for (String l : L) { String[] p=l.trim().split("\\s+"); S.add(toAddr(p[0]));
      new DisassembleCommand(toAddr(p[0]), null, true).applyTo(currentProgram); }
    for (Address s : S) new CreateFunctionCmd(s).applyTo(currentProgram);
    DecompInterface di = new DecompInterface(); di.setOptions(new DecompileOptions()); di.openProgram(currentProgram);
    PrintWriter w = new PrintWriter(new BufferedWriter(new FileWriter(a[1])));
    long lo=Long.parseLong(a[2],16), hi=Long.parseLong(a[3],16); int n=0;
    for (Address s : S) { if (s.getOffset()<lo||s.getOffset()>=hi) continue;
      Function f=getFunctionAt(s); if (f==null){ w.println("//@@ "+s+" NOFUNC"); continue; }
      DecompileResults r = di.decompileFunction(f, 60, monitor);
      w.println("//@@ " + s + " " + f.getBody().getNumAddresses());
      w.println(r.getDecompiledFunction()==null ? "// FAILED "+r.getErrorMessage() : r.getDecompiledFunction().getC()); n++; }
    w.close(); println("total " + n);
  }
}
