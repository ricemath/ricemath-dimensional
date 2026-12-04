% Checked MATLAB/Octave example. All numbers are test numbers, not property data.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Re: %.12g\n', ricemath.dimensional.reynolds(2, 3, 4, 2));
fprintf('Pr single: %.12g\n', ricemath.dimensional.prandtl(single(2), 3, 4));
fprintf('Sc: %.12g\n', ricemath.dimensional.schmidt(6, 2));
fprintf('Gr: %.12g\n', ricemath.dimensional.grashof(2, 1, 3, 2, 2));
rational = ricemath.dimensional.rational_new(int64(6), int64(4));
fprintf('rational: %.12g/%.12g\n', rational.num, rational.den);
[value, err] = ricemath.dimensional.mach(1, 0);
fprintf('error: %.12g; %s; field %s; empty %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
