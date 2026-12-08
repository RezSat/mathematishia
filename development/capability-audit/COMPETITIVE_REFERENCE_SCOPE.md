# Competitive mathematical reference scope

Main 2671d5a6ff70659cfa9ead17e87272e358b18090; checked 2026-12-09. Competitor documents are scope evidence, not a benchmark or instructions to copy code.
- SymPy holonomic: https://docs.sympy.org/latest/modules/holonomic/index.html — closure and manipulation of differential-equation-defined functions. MAT-ODE-1101/1102/1103.
- SymPy polynomial domains: https://docs.sympy.org/latest/modules/polys/domainsintro.html — exact coefficient domains and polynomial rings; existing field and ideal tasks plus MAT-ALG-1101/1102/1103/1104.
- Wolfram differential equations: https://reference.wolfram.com/language/guide/DifferentialEquations.html?view=all — symbolic/numerical ODE, PDE, DAE/DDE; MAT-ODE-1104 bounded DAE, DDE still gap.
- Wolfram special functions: https://reference.wolfram.com/language/guide/SpecialFunctions.html — broad special-function and symbolic representation scope; MAT-TRN-1101–1104 are bounded follow-ons, not complete coverage.
- NIST DLMF https://dlmf.nist.gov/15.2, https://dlmf.nist.gov/15.6, https://dlmf.nist.gov/16.2 — hypergeometric definitions and integral normalization. The engine-specific tail bounds in MAT-TRN-1101/1102 are derived proposals and require independent review.
Remaining broader gaps: efficient exact domains, general differential towers and real multivariate QE, complex branch continuation, sparse eigen/optimization, nonlinear/functional DE, special-function families, and systematic educational/corpus/installed-interface acceptance. Avoid artificial counts.

Additional scope evidence:
- https://docs.scipy.org/doc/scipy/reference/sparse.linalg.html — sparse iterative/eigen methods; MAT-LIN-1201/1202/1203.
- https://doc.sagemath.org/html/en/reference/ — number fields, groups and combinatorics; MAT-NTH-1101/1201/1202, MAT-ADV-1101, MAT-DIS-1201.
- https://docs.sympy.org/latest/modules/codegen.html and https://docs.sympy.org/latest/modules/tensor/ — verified IR/export and indexed tensors MAT-IO-1202/MAT-ADV-1201.
- https://reference.wolfram.com/language/guide/ControlSystems.html and https://reference.wolfram.com/language/guide/SignalProcessing.html — bounded native control/filter tasks MAT-APP-1201/1202. No claim competitor algorithms copied or complete.
