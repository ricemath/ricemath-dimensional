function out = froude(varargin)
% FROUDE Call the C froude function.
% Usage: out = ricemath.dimensional.froude(v, g, l)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('froude', varargin{:});
end
