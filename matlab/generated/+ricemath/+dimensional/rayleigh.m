function out = rayleigh(varargin)
% RAYLEIGH Call the C rayleigh function.
% Usage: out = ricemath.dimensional.rayleigh(g, beta, dt, l, nu, alpha)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('rayleigh', varargin{:});
end
