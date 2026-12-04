function out = mass_peclet(varargin)
% MASS_PECLET Call the C mass_peclet function.
% Usage: out = ricemath.dimensional.mass_peclet(v, l, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('mass_peclet', varargin{:});
end
