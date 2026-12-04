function out = morton(varargin)
% MORTON Call the C morton function.
% Usage: out = ricemath.dimensional.morton(g, mu, drho, rho, sigma)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('morton', varargin{:});
end
