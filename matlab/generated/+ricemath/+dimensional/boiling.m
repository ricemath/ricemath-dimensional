function out = boiling(varargin)
% BOILING Call the C boiling function.
% Usage: out = ricemath.dimensional.boiling(q, mass_flux, h_fg)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('boiling', varargin{:});
end
