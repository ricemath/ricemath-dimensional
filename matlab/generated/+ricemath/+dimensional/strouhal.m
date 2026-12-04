function out = strouhal(varargin)
% STROUHAL Call the C strouhal function.
% Usage: out = ricemath.dimensional.strouhal(f, l, v)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('strouhal', varargin{:});
end
