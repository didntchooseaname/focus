#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Calcul\n\nLa racine $\\sqrt{x^2 + 1}$ est ici.\n\n$$\n\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}\n$$\n\nFin.\n' > "$vault/Calcul.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 calcul -s 300 -k Return -s 1200
grim "$run/formulas.png"; look formulas
type_in -M ctrl -k End -m ctrl -s 100 -s 20 ' Et $\frac{a' -s 600
look formula-open
type_in -s 20 '}{b}$' -s 1500
says "a formula is written as it is typed" '^Fin. Et \$.frac{a}{b}\$$' "$vault/Calcul.md"
type_in -k Up -s 600
look formula-written
{
    printf '# Cours\n\n$$E = mc^2 \\tag{1} \\label{one}$$\n\n$\\ce{SO4^2- + Ba^2+ -> BaSO4 v}$ et $\\ce{^{227}_{90}Th+}$, $\\ce{N2 + 3H2 <=>[Fe][400 K] 2NH3}$, voir $\\eqref{one}$.\n\n'
    printf '$${a \\over b + 1} + {n \\choose k} = \\overrightarrow{AB} + \\underleftrightarrow{x + y + z} + \\overbracket{abc}$$\n\n$$\\bra{x} A \\ket{\\psi} \\quad \\Braket{\\frac{a}{b} | c} \\quad A \\xmapsto[bas]{haut} B \\quad a \\lesssim b \\quad \\color{teal}\\overleftarrow{CD}$$\n\n'
    printf '$$\\begin{CD} A @>f>> B @= C \\\\ @VgVV @VVhV @| \\\\ D @>>k> E @<<< F \\end{CD}$$\n\n$$\\begin{rcases} a & b \\\\ c & d \\end{rcases} \\Rightarrow \\left\\Uparrow \\frac{a}{b} \\right\\downarrow \\Big\\Updownarrow$$\n\nFin.\n'
} > "$vault/Cours.md"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 cours -s 300 -k Return -s 1500
look formula-course
end
