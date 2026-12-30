#!/usr/bin/env python3
"""Independent hex8 cantilever FEM cross-check (pure Python).
Cantilever L=10, 1x1 section, E=30GPa, tip load 1MN.
Mesh 8x2x2 hex8, dense solve via Gaussian elimination."""
import itertools, math

E, nu = 30e9, 0.2
lam = E*nu/((1+nu)*(1-2*nu)); mu = E/(2*(1+nu))
D = [[0.0]*6 for _ in range(6)]
for i in range(3):
    for j in range(3):
        D[i][j] = lam + (2*mu if i == j else 0)
for i in range(3, 6):
    D[i][i] = mu

def shape(xi, eta, ze):
    signs = [(-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),
             (-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1)]
    N, dN = [], []
    for a, b, c in signs:
        N.append(0.125*(1+a*xi)*(1+b*eta)*(1+c*ze))
        dN.append([0.125*a*(1+b*eta)*(1+c*ze),
                   0.125*b*(1+a*xi)*(1+c*ze),
                   0.125*c*(1+a*xi)*(1+b*eta)])
    return N, dN

nx, ny, nz = 8, 2, 2
L, W, H = 10.0, 1.0, 1.0
nodes = {}
for iz in range(nz+1):
    for iy in range(ny+1):
        for ix in range(nx+1):
            nodes[(ix,iy,iz)] = len(nodes)
coords = [None]*len(nodes)
for (ix,iy,iz), idx in nodes.items():
    coords[idx] = (L*ix/nx, W*iy/ny, H*iz/nz)
ndof = len(nodes)*3
K = [[0.0]*ndof for _ in range(ndof)]
F = [0.0]*ndof
gp = [-1/math.sqrt(3), 1/math.sqrt(3)]
for ex in range(nx):
    for ey in range(ny):
        for ez in range(nz):
            en = [nodes[(ex,ey,ez)], nodes[(ex+1,ey,ez)],
                  nodes[(ex+1,ey+1,ez)], nodes[(ex,ey+1,ez)],
                  nodes[(ex,ey,ez+1)], nodes[(ex+1,ey,ez+1)],
                  nodes[(ex+1,ey+1,ez+1)], nodes[(ex,ey+1,ez+1)]]
            ke = [[0.0]*24 for _ in range(24)]
            for xi, eta, ze in itertools.product(gp, gp, gp):
                _, dN = shape(xi, eta, ze)
                J = [[sum(dN[c][r]*coords[en[c]][col]
                          for c in range(8)) for col in range(3)]
                     for r in range(3)]
                det = (J[0][0]*(J[1][1]*J[2][2]-J[1][2]*J[2][1])
                       - J[0][1]*(J[1][0]*J[2][2]-J[1][2]*J[2][0])
                       + J[0][2]*(J[1][0]*J[2][1]-J[1][1]*J[2][0]))
                # inverse transpose via adjugate
                inv = [[0.0]*3 for _ in range(3)]
                inv[0][0] = (J[1][1]*J[2][2]-J[1][2]*J[2][1])/det
                inv[0][1] = (J[0][2]*J[2][1]-J[0][1]*J[2][2])/det
                inv[0][2] = (J[0][1]*J[1][2]-J[0][2]*J[1][1])/det
                inv[1][0] = (J[1][2]*J[2][0]-J[1][0]*J[2][2])/det
                inv[1][1] = (J[0][0]*J[2][2]-J[0][2]*J[2][0])/det
                inv[1][2] = (J[0][2]*J[1][0]-J[0][0]*J[1][2])/det
                inv[2][0] = (J[1][0]*J[2][1]-J[1][1]*J[2][0])/det
                inv[2][1] = (J[0][1]*J[2][0]-J[0][0]*J[2][1])/det
                inv[2][2] = (J[0][0]*J[1][1]-J[0][1]*J[1][0])/det
                dxyz = [[sum(inv[r][s]*dN[c][s] for s in range(3))
                         for r in range(3)] for c in range(8)]
                B = [[0.0]*24 for _ in range(6)]
                for c in range(8):
                    dx, dy, dz = dxyz[c]
                    B[0][3*c] = dx; B[1][3*c+1] = dy; B[2][3*c+2] = dz
                    B[3][3*c] = dy; B[3][3*c+1] = dx
                    B[4][3*c+1] = dz; B[4][3*c+2] = dy
                    B[5][3*c] = dz; B[5][3*c+2] = dx
                DB = [[sum(D[r][s]*B[s][j] for s in range(6))
                       for j in range(24)] for r in range(6)]
                for i in range(24):
                    for j in range(24):
                        ke[i][j] += det*sum(B[r][i]*DB[r][j]
                                            for r in range(6))
            for a in range(8):
                for b in range(8):
                    for i in range(3):
                        for j in range(3):
                            K[3*en[a]+i][3*en[b]+j] += ke[3*a+i][3*b+j]
# tip load distributed, fix x=0
tip = [idx for (ix,iy,iz), idx in nodes.items() if ix == nx]
for idx in tip:
    F[3*idx+2] -= 1e6/len(tip)
fixed = set()
for (ix,iy,iz), idx in nodes.items():
    if ix == 0:
        fixed.update([3*idx, 3*idx+1, 3*idx+2])
free = [i for i in range(ndof) if i not in fixed]
n = len(free)
A = [[K[free[i]][free[j]] for j in range(n)] + [F[free[i]]]
     for i in range(n)]
for col in range(n):
    piv = max(range(col, n), key=lambda r: abs(A[r][col]))
    A[col], A[piv] = A[piv], A[col]
    d = A[col][col]
    for j in range(col, n+1):
        A[col][j] /= d
    for r in range(n):
        if r != col and A[r][col] != 0:
            f = A[r][col]
            for j in range(col, n+1):
                A[r][j] -= f*A[col][j]
u = [0.0]*ndof
for i, dof in enumerate(free):
    u[dof] = A[i][n]
tip_disp = sum(u[3*idx+2] for idx in tip)/len(tip)*1000
exact = 1e6*10**3/(3*30e9*(1/12))*1000
ratio = abs(tip_disp)/exact
# Fully integrated hex8 elements lock in bending. For two layers, 3/4 of the
# bending energy is membrane action between layers and 1/4 is bending of each
# element, stiffened by parasitic shear (G/E)(length/height)^2.
le, he = L/nx, H/nz
expected = 1/(0.75 + 0.25*(1 + mu/E*(le/he)**2))
print(f"python hex8 tip {tip_disp:.2f} mm (load points down), beam theory "
      f"{exact:.2f} mm, ratio {ratio:.3f}, expected with locking "
      f"{expected:.3f}, nodes {len(nodes)}")
if not (tip_disp < 0 and abs(ratio - expected) < 0.05*expected):
    raise SystemExit("cross-check failed: deflection is not the expected one")
