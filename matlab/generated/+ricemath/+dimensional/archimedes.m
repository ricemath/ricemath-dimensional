function out = archimedes(varargin)
% ARCHIMEDES Call the C archimedes function.
% Usage: out = ricemath.dimensional.archimedes(rho, drho, g, l, mu)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('archimedes', varargin{:});
end
