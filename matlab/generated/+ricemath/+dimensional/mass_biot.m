function out = mass_biot(varargin)
% MASS_BIOT Call the C mass_biot function.
% Usage: out = ricemath.dimensional.mass_biot(hm, l, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('mass_biot', varargin{:});
end
